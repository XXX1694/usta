import { notFound, RequestError } from "./errors.ts";

export type Answer = {
  status: number;
  body: unknown;
};

export type RouteCall = {
  params: string[];
  query: URLSearchParams;
  input: Record<string, unknown>;
};

export type Route = {
  method: string;
  path: string;
  status?: number;
  run: (call: RouteCall) => unknown;
};

export type Log = (text: string) => void;

function matchPath(pattern: string, path: string): string[] | undefined {
  const wanted = pattern.split("/");
  const given = path.split("/");
  if (wanted.length !== given.length) {
    return undefined;
  }
  const params: string[] = [];
  for (const [index, part] of wanted.entries()) {
    if (part.startsWith(":")) {
      params.push(decodeURIComponent(given[index]));
    } else if (part !== given[index]) {
      return undefined;
    }
  }
  return params;
}

export function dispatch(
  routes: Route[],
  log: Log,
  method: string,
  url: string,
  input: Record<string, unknown>,
): Answer {
  const { pathname, searchParams } = new URL(url, "http://localhost");
  try {
    for (const route of routes) {
      const params = route.method === method ? matchPath(route.path, pathname) : undefined;
      if (params) {
        const body = route.run({ params, query: searchParams, input });
        return { status: route.status ?? 200, body };
      }
    }
    throw notFound(`no such page: ${method} ${pathname}`);
  } catch (error) {
    if (error instanceof RequestError) {
      return { status: error.status, body: { error: error.message } };
    }
    const problem = error instanceof Error ? error : new Error(String(error));
    log(`${method} ${url} failed\n${problem.stack}`);
    return { status: 500, body: { error: problem.message } };
  }
}
