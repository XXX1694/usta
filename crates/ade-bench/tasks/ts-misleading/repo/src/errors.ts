export class RequestError extends Error {
  readonly status: number;

  constructor(status: number, message: string) {
    super(message);
    this.name = "RequestError";
    this.status = status;
  }
}

export function badRequest(message: string): RequestError {
  return new RequestError(400, message);
}

export function notFound(message: string): RequestError {
  return new RequestError(404, message);
}

export function conflict(message: string): RequestError {
  return new RequestError(409, message);
}
