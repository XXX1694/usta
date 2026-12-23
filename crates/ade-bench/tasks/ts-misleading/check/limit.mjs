import { spawn } from "node:child_process";

const [seconds, command, ...args] = process.argv.slice(2);
const child = spawn(command, args, { stdio: "inherit", detached: true });

function killGroup() {
  try {
    process.kill(-child.pid, "SIGKILL");
  } catch {}
}

const timer = setTimeout(() => {
  console.log(`did not finish within ${seconds} s: ${args.join(" ")}`);
  killGroup();
}, Number(seconds) * 1000);

for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) {
  process.on(signal, () => {
    killGroup();
    process.exit(1);
  });
}

child.on("error", (error) => {
  console.log(`cannot start ${command}: ${error.message}`);
  process.exit(1);
});

child.on("exit", (code) => {
  clearTimeout(timer);
  killGroup();
  process.exit(code ?? 1);
});
