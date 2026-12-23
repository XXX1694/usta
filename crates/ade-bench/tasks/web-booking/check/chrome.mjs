import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const DEFAULT = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const CALL_MS = 10_000;

export class PageError extends Error {}

export function launchChrome() {
  const binary = process.env.CHROME || DEFAULT;
  if (!existsSync(binary)) {
    throw new Error(`Google Chrome is not at ${binary}`);
  }
  const profile = mkdtempSync(join(tmpdir(), "bench-chrome-"));
  const child = spawn(
    binary,
    [
      "--headless=new",
      "--remote-debugging-pipe",
      `--user-data-dir=${profile}`,
      "--no-first-run",
      "--no-default-browser-check",
      "--disable-background-networking",
      "--disable-component-update",
      "--disable-default-apps",
      "--disable-extensions",
      "--disable-sync",
      "--disable-breakpad",
      "--disable-crash-reporter",
      "--disable-gpu",
      "--disable-features=Translate,MediaRouter,OptimizationHints",
      "--password-store=basic",
      "--use-mock-keychain",
      "--mute-audio",
      "--lang=en-US",
      "--window-size=1200,1600",
      "about:blank",
    ],
    { stdio: ["ignore", "ignore", "ignore", "pipe", "pipe"] },
  );

  const waiting = new Map();
  const listeners = new Set();
  let lastId = 0;
  let rest = Buffer.alloc(0);
  let gone = false;

  const ended = new Promise((resolve) => {
    child.on("exit", () => {
      gone = true;
      for (const { reject } of waiting.values()) {
        reject(new Error("Chrome has stopped"));
      }
      waiting.clear();
      resolve();
    });
    child.on("error", resolve);
  });

  child.stdio[3].on("error", () => {});
  child.stdio[4].on("error", () => {});
  child.stdio[4].on("data", (chunk) => {
    rest = Buffer.concat([rest, chunk]);
    for (let end = rest.indexOf(0); end >= 0; end = rest.indexOf(0)) {
      const message = JSON.parse(rest.subarray(0, end).toString("utf8"));
      rest = rest.subarray(end + 1);
      const call = waiting.get(message.id);
      if (call) {
        waiting.delete(message.id);
        clearTimeout(call.timer);
        if (message.error) {
          call.reject(new PageError(message.error.message));
        } else {
          call.resolve(message.result);
        }
      } else {
        for (const listener of listeners) {
          listener(message);
        }
      }
    }
  });

  function send(method, params = {}, sessionId) {
    return new Promise((resolve, reject) => {
      if (gone) {
        reject(new Error("Chrome has stopped"));
        return;
      }
      const id = (lastId += 1);
      const timer = setTimeout(() => {
        waiting.delete(id);
        reject(new PageError(`the page did not answer (${method})`));
      }, CALL_MS);
      waiting.set(id, { resolve, reject, timer });
      child.stdio[3].write(`${JSON.stringify({ id, method, params, sessionId })}\0`);
    });
  }

  function killNow() {
    if (!gone) {
      child.kill("SIGKILL");
    }
    try {
      rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 100 });
    } catch {}
  }

  async function close() {
    send("Browser.close").catch(() => {});
    await Promise.race([ended, new Promise((resolve) => setTimeout(resolve, 3000))]);
    if (!gone) {
      child.kill("SIGKILL");
      await ended;
    }
    killNow();
  }

  return { send, close, killNow, listen: (listener) => listeners.add(listener), unlisten: (listener) => listeners.delete(listener) };
}

const KEYS = {
  Tab: { code: "Tab", windowsVirtualKeyCode: 9 },
  Enter: { code: "Enter", windowsVirtualKeyCode: 13, text: "\r" },
  " ": { code: "Space", windowsVirtualKeyCode: 32, text: " " },
  Backspace: { code: "Backspace", windowsVirtualKeyCode: 8 },
};

export async function openPage(chrome, url, { zone, width, height = 1600 } = {}) {
  const { browserContextId } = await chrome.send("Target.createBrowserContext");
  const { targetId } = await chrome.send("Target.createTarget", { url: "about:blank", browserContextId });
  const { sessionId } = await chrome.send("Target.attachToTarget", { targetId, flatten: true });
  const send = (method, params) => chrome.send(method, params, sessionId);
  const dialogs = [];
  let loaded = 0;

  const listener = (message) => {
    if (message.sessionId !== sessionId) {
      return;
    }
    if (message.method === "Page.javascriptDialogOpening") {
      dialogs.push(message.params.message);
      send("Page.handleJavaScriptDialog", { accept: true }).catch(() => {});
    }
    if (message.method === "Page.loadEventFired") {
      loaded += 1;
    }
  };
  chrome.listen(listener);

  await send("Page.enable");
  await send("Runtime.enable");
  await send("DOM.enable");
  await send("Accessibility.enable");
  await send("Emulation.setFocusEmulationEnabled", { enabled: true });
  if (zone) {
    await send("Emulation.setTimezoneOverride", { timezoneId: zone });
  }
  if (width) {
    await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 2, mobile: true });
  }

  async function run(body, ...args) {
    const expression = `(${body})(...${JSON.stringify(args)})`;
    const { result, exceptionDetails } = await send("Runtime.evaluate", {
      expression,
      returnByValue: true,
      awaitPromise: true,
    });
    if (exceptionDetails) {
      const text = exceptionDetails.exception?.description ?? exceptionDetails.text;
      throw new PageError(text.split("\n")[0]);
    }
    return result.value;
  }

  async function until(what, probe, ms = 2500) {
    const end = Date.now() + ms;
    let last;
    for (;;) {
      try {
        last = await probe();
      } catch (error) {
        if (!(error instanceof PageError)) {
          throw error;
        }
        last = false;
      }
      if (last) {
        return last;
      }
      if (Date.now() > end) {
        throw new PageError(what);
      }
      await new Promise((resolve) => setTimeout(resolve, 30));
    }
  }

  async function press(key) {
    const { text, ...rest } = KEYS[key];
    await send("Input.dispatchKeyEvent", { type: text ? "keyDown" : "rawKeyDown", key, text, ...rest });
    await send("Input.dispatchKeyEvent", { type: "keyUp", key, ...rest });
  }

  async function click(id) {
    const spot = await run(async (wanted) => {
      const moving = document.getAnimations().map((animation) => animation.finished);
      await Promise.race([Promise.allSettled(moving), new Promise((resolve) => setTimeout(resolve, 800))]);
      const element = document.getElementById(wanted);
      if (!element) {
        return null;
      }
      element.scrollIntoView({ block: "center", behavior: "instant" });
      const box = element.getBoundingClientRect();
      return box.width > 0 && box.height > 0 ? { x: box.x + box.width / 2, y: box.y + box.height / 2 } : null;
    }, id);
    if (!spot) {
      throw new PageError(`there is no visible #${id} to click`);
    }
    const at = { ...spot, button: "left", clickCount: 1 };
    await send("Input.dispatchMouseEvent", { ...at, type: "mousePressed" });
    await send("Input.dispatchMouseEvent", { ...at, type: "mouseReleased" });
  }

  async function nameOf(id) {
    const { result } = await send("Runtime.evaluate", { expression: `document.getElementById(${JSON.stringify(id)})` });
    if (!result.objectId) {
      throw new PageError(`there is no #${id}`);
    }
    const { nodes } = await send("Accessibility.getPartialAXTree", { objectId: result.objectId, fetchRelatives: false });
    return nodes[0]?.name?.value ?? "";
  }

  async function close() {
    chrome.unlisten(listener);
    await chrome.send("Target.disposeBrowserContext", { browserContextId }).catch(() => {});
  }

  await send("Page.navigate", { url });
  await until("the page did not load", async () => loaded > 0 && (await run(() => document.readyState === "complete")), 8000);

  return { send, run, until, press, click, nameOf, close, dialogs };
}
