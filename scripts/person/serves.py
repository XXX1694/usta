import http.server
import sys
import time

COLOUR = sys.argv[2]
PAGE = f"""<!doctype html><title>The tide table</title>
<body style="margin:0;background:{COLOUR}"><h1>The tide table</h1></body>"""


class Answers(http.server.BaseHTTPRequestHandler):
    def log_message(self, form, *words):
        with open(sys.argv[3], "a") as told:
            print(f"{time.strftime('%H:%M:%S')} page {form % words}", file=told)

    def do_GET(self):
        said = PAGE.encode()
        self.send_response(200)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(said)))
        self.end_headers()
        self.wfile.write(said)


server = http.server.ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1])), Answers)
print(f"  Local:   http://localhost:{sys.argv[1]}/", flush=True)
server.serve_forever()
