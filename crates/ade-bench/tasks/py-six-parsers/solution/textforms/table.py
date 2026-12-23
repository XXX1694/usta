from textforms.common import ParseError

BLANKS = " \t"
SPECIAL = ';"\n\r'


class Reader:
    def __init__(self, text):
        self.text = text
        self.position = 0
        self.line = 1

    @property
    def at_end(self):
        return self.position >= len(self.text)

    def line_end(self):
        for end in ("\r\n", "\n"):
            if self.text.startswith(end, self.position):
                return len(end)
        return 0

    def skip_blanks(self):
        while not self.at_end and self.text[self.position] in BLANKS:
            self.position += 1

    def skip_line(self):
        end = self.text.find("\n", self.position)
        self.position = len(self.text) if end < 0 else end + 1
        self.line += 1

    def skips(self):
        if self.text[self.position] == "#":
            return True
        start = self.position
        self.skip_blanks()
        empty = self.at_end or self.line_end() > 0
        self.position = start
        return empty

    def quoted(self):
        opened = self.line
        self.position += 1
        value = ""
        while True:
            end = self.text.find('"', self.position)
            if end < 0:
                raise ParseError("the quoted field is never closed", opened)
            piece = self.text[self.position : end]
            value += piece
            self.line += piece.count("\n")
            self.position = end + 1
            if self.text[self.position : self.position + 1] != '"':
                break
            value += '"'
            self.position += 1
        self.skip_blanks()
        if not (self.at_end or self.line_end() or self.text[self.position] == ";"):
            raise ParseError("text after a quoted field", self.line)
        return value

    def bare(self):
        start = self.position
        while not (self.at_end or self.line_end() or self.text[self.position] == ";"):
            self.position += 1
        return self.text[start : self.position].strip(BLANKS) or None

    def field(self):
        self.skip_blanks()
        if not self.at_end and self.text[self.position] == '"':
            return self.quoted()
        return self.bare()

    def row(self):
        fields = [self.field()]
        while not self.at_end and self.text[self.position] == ";":
            self.position += 1
            fields.append(self.field())
        self.position += self.line_end()
        self.line += 1
        return fields


def read_table(text):
    reader = Reader(text)
    rows = []
    while not reader.at_end:
        if reader.skips():
            reader.skip_line()
            continue
        started = reader.line
        row = reader.row()
        if rows and len(row) != len(rows[0]):
            raise ParseError(f"{len(row)} fields instead of {len(rows[0])}", started)
        rows.append(row)
    return rows


def needs_quotes(field, first):
    if not field or field[0] in BLANKS or field[-1] in BLANKS:
        return True
    return any(sign in field for sign in SPECIAL) or (first and field[0] == "#")


def write_field(field, first):
    if field is None:
        return ""
    if needs_quotes(field, first):
        return '"' + field.replace('"', '""') + '"'
    return field


def write_table(rows):
    text = ""
    for row in rows:
        if len(row) == 0 or list(row) == [None]:
            raise ParseError("a row without a value cannot be written")
        if len(row) != len(rows[0]):
            raise ParseError("the rows have different numbers of fields")
        text += ";".join(write_field(field, i == 0) for i, field in enumerate(row)) + "\n"
    return text
