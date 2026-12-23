import { readFileSync } from "node:fs";
import { createServer, type IncomingMessage } from "node:http";
import { createApp } from "./app.ts";
import { formatDay, parseDay } from "./days.ts";

const port = Number(process.argv[2] ?? 8080);
const dataFile = new URL("../data/rentals.json", import.meta.url);

function today(): Date {
  return parseDay(process.env.TODAY ?? formatDay(new Date()));
}

async function readInput(request: IncomingMessage): Promise<Record<string, unknown>> {
  let text = "";
  for await (const chunk of request) {
    text += chunk;
  }
  const value = text === "" ? {} : JSON.parse(text);
  return typeof value === "object" && value !== null ? value : {};
}

const app = createApp(JSON.parse(readFileSync(dataFile, "utf8")), today, console.error);

const server = createServer(async (request, response) => {
  const send = (status: number, body: unknown) => {
    response.writeHead(status, { "content-type": "application/json" });
    response.end(`${JSON.stringify(body)}\n`);
  };
  try {
    const input = await readInput(request);
    const answer = app.handle(request.method ?? "GET", request.url ?? "/", input);
    send(answer.status, answer.body);
  } catch {
    send(400, { error: "the body is not JSON" });
  }
});

server.listen(port, "127.0.0.1", () => {
  console.log(`tool rental on http://127.0.0.1:${port}`);
});
