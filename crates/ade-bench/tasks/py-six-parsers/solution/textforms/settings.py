import re

from textforms.common import ParseError

NAME = r"[A-Za-z0-9_.-]+"
SECTION = re.compile(rf"\[[ \t]*({NAME})[ \t]*(?::[ \t]*({NAME})[ \t]*)?\](.*)", re.DOTALL)
SETTING = re.compile(rf"({NAME})(\[\])?[ \t]*=(.*)", re.DOTALL)
COMMENT = re.compile(r"[ \t][#;]")
REFERENCE = re.compile(rf"\{{(?:({NAME}):)?({NAME})\}}")
WHOLE_NUMBER = re.compile(r"-?(?:0|[1-9][0-9]*)")
BLANKS = " \t"
ESCAPES = {'"': '"', "\\": "\\", "n": "\n", "t": "\t"}


class Section:
    def __init__(self, parent=None):
        self.values = {}
        self.plain = set()
        self.lists = set()
        if parent:
            for key, value in parent.values.items():
                self.values[key] = list(value) if isinstance(value, list) else value


class Reader:
    def __init__(self):
        self.sections = {}
        self.current = Section()
        self.top = self.current
        self.line = 0

    def fail(self, message):
        raise ParseError(message, self.line)

    def read(self, text):
        for line in re.split(r"\r?\n", text):
            self.line += 1
            line = line.strip(BLANKS)
            if not line or line[0] in "#;":
                continue
            if line[0] == "[":
                self.open_section(line)
            else:
                self.set_value(line)
        result = {"": self.top.values} if self.top.values else {}
        result.update((name, section.values) for name, section in self.sections.items())
        return result

    def open_section(self, line):
        found = SECTION.fullmatch(line)
        if not found or self.without_comment(found[3]):
            self.fail("not a section line")
        name, parent = found[1], found[2]
        if parent:
            if name in self.sections:
                self.fail(f"the section {name} was opened before")
            if parent not in self.sections:
                self.fail(f"there is no section {parent}")
            self.sections[name] = Section(self.sections[parent])
        self.current = self.sections.setdefault(name, Section())

    def set_value(self, line):
        found = SETTING.fullmatch(line)
        if not found:
            self.fail("neither a section nor a setting")
        key, is_list, text = found[1], found[2], found[3]
        section = self.current
        if key in section.plain or (key in section.lists and not is_list):
            self.fail(f"{key} was set before")
        value = self.read_value(text)
        if not is_list:
            section.plain.add(key)
            section.values[key] = value
            return
        section.lists.add(key)
        if not isinstance(section.values.get(key), list):
            section.values[key] = []
        section.values[key].append(value)

    def without_comment(self, text):
        found = COMMENT.search(text)
        return (text[: found.start()] if found else text).strip(BLANKS)

    def read_value(self, text):
        if text.lstrip(BLANKS).startswith('"'):
            return self.read_quoted(text.lstrip(BLANKS))
        bare = self.without_comment(text)
        if bare in ("true", "false"):
            return bare == "true"
        if WHOLE_NUMBER.fullmatch(bare):
            return int(bare)
        return self.fill_in(bare, escapes=False)[0]

    def read_quoted(self, text):
        value, end = self.fill_in(text, escapes=True, position=1)
        if self.without_comment(text[end:]):
            self.fail("text after the quoted value")
        return value

    def fill_in(self, text, escapes, position=0):
        value = ""
        while position < len(text):
            sign = text[position]
            position += 1
            if escapes and sign == '"':
                return value, position
            if escapes and sign == "\\":
                if text[position : position + 1] not in ESCAPES:
                    self.fail("unknown escape")
                value += ESCAPES[text[position]]
                position += 1
            elif sign == "$" and text[position : position + 1] == "$":
                value += "$"
                position += 1
            elif sign == "$" and text[position : position + 1] == "{":
                found = REFERENCE.match(text, position)
                if not found:
                    self.fail("not a reference")
                value += self.look_up(found[1], found[2])
                position = found.end()
            else:
                value += sign
        if escapes:
            self.fail("the quoted value is never closed")
        return value, position

    def look_up(self, name, key):
        section = self.sections.get(name) if name else self.current
        if section is None or key not in section.values:
            self.fail(f"there is no value for {key}")
        value = section.values[key]
        if isinstance(value, list):
            self.fail(f"{key} is a list")
        if isinstance(value, bool):
            return "true" if value else "false"
        return str(value)


def read_settings(text):
    return Reader().read(text)
