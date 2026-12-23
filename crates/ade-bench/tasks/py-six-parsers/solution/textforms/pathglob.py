from textforms.common import Cursor, ParseError

ANY = ("any",)
STAR = ("star",)
OPEN = ("open",)
CLOSE = ("close",)
COMMA = ("comma",)
SLASH = ("slash",)
POINT = ("text", ".")


def read_class(cursor):
    negated = cursor.accept("!")
    ranges = []
    while not ranges or cursor.peek() != "]":
        if cursor.at_end:
            raise ParseError("a class is never closed")
        low = cursor.take()
        high = low
        after = cursor.peek(2)
        if after[:1] == "-" and len(after) == 2 and after[1] != "]":
            cursor.take()
            high = cursor.take()
        if "/" in (low, high):
            raise ParseError("a slash inside a class")
        if high < low:
            raise ParseError(f"the range {low}-{high} runs backwards")
        ranges.append((low, high))
    cursor.take()
    return ("class", negated, tuple(ranges))


def read_escape(cursor):
    sign = cursor.take()
    if sign in ("", "/"):
        raise ParseError("nothing to escape after a backslash")
    return ("text", sign)


def tokenize(pattern):
    cursor = Cursor(pattern)
    simple = {"?": ANY, "*": STAR, "{": OPEN, "}": CLOSE, ",": COMMA, "/": SLASH}
    tokens = []
    while not cursor.at_end:
        sign = cursor.take()
        if sign == "[":
            tokens.append(read_class(cursor))
        elif sign == "\\":
            tokens.append(read_escape(cursor))
        else:
            tokens.append(simple.get(sign, ("text", sign)))
    return tokens


def expand(tokens, position, depth):
    finished = []
    current = [[]]
    while position < len(tokens):
        token = tokens[position]
        position += 1
        if token == OPEN:
            choices, position = expand(tokens, position, depth + 1)
            current = [left + right for left in current for right in choices]
        elif token == CLOSE:
            if depth == 0:
                raise ParseError("a closing brace without an opening one")
            return finished + current, position
        elif token == COMMA and depth > 0:
            finished += current
            current = [[]]
        else:
            literal = ("text", ",") if token == COMMA else token
            current = [left + [literal] for left in current]
    if depth > 0:
        raise ParseError("a brace is never closed")
    return current, position


def split_segments(tokens):
    segments = [[]]
    for token in tokens:
        if token == SLASH:
            segments.append([])
        else:
            segments[-1].append(token)
    if not all(segments):
        raise ParseError("the pattern has an empty segment")
    return segments


def fits_sign(token, sign):
    if token[0] == "text":
        return token[1] == sign
    if token[0] == "class":
        return any(low <= sign <= high for low, high in token[2]) != token[1]
    return True


def fits_name(segment, name):
    if name.startswith(".") and segment[0] != POINT:
        return False
    reachable = {0}
    for token in segment:
        if token == STAR:
            reachable = set(range(min(reachable), len(name) + 1))
        else:
            reachable = {i + 1 for i in reachable if i < len(name) and fits_sign(token, name[i])}
        if not reachable:
            return False
    return len(name) in reachable


def fits_path(segments, names):
    reachable = {0}
    for index, segment in enumerate(segments):
        following = set()
        for start in reachable:
            if segment != [STAR, STAR]:
                if start < len(names) and fits_name(segment, names[start]):
                    following.add(start + 1)
                continue
            if index < len(segments) - 1:
                following.add(start)
            while start < len(names) and not names[start].startswith("."):
                start += 1
                following.add(start)
        reachable = following
    return len(names) in reachable


def match(pattern, path):
    choices, _ = expand(tokenize(pattern), 0, 0)
    patterns = [split_segments(tokens) for tokens in choices]
    names = path.split("/")
    return any(fits_path(segments, names) for segments in patterns)
