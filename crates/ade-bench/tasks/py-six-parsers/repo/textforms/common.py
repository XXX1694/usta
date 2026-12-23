class ParseError(ValueError):
    def __init__(self, message, line=None):
        super().__init__(message if line is None else f"line {line}: {message}")
        self.message = message
        self.line = line


class Cursor:
    def __init__(self, text):
        self.text = text
        self.position = 0

    @property
    def at_end(self):
        return self.position >= len(self.text)

    def peek(self, size=1):
        return self.text[self.position : self.position + size]

    def take(self, size=1):
        taken = self.peek(size)
        self.position += len(taken)
        return taken

    def accept(self, prefix):
        if self.text.startswith(prefix, self.position):
            self.position += len(prefix)
            return True
        return False

    def take_while(self, allowed):
        start = self.position
        while not self.at_end and self.text[self.position] in allowed:
            self.position += 1
        return self.text[start : self.position]
