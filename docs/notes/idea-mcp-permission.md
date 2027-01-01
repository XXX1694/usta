# idea/mcp-permission

## Changelog

- The request for a call of an MCP server says which server it goes to, whether it only reads, changes data or may change it, and warns when other people can read what is written there.

## Progress

- Б-97. `Wish` carries `Abroad`: the server, what the tool touches and whether others read it. It is worked out from the raw name of the tool in `Request::wish`, before the card keeps only the spoken label, because the label loses the name of a plugin's server. A card kept from before this version has no such line.
- There are three answers, not two. `query` or `navigate` say neither, and a card that claims "changes" there would be wrong as often as right, so it says "may change". `is_quiet`, which decides when Usta asks, is the same as before; the tests of `guarded` hold it.
- The warning stands only on a call that may write. Nobody in Linear sees that an issue was read.
- It goes by names alone. A server that calls a deletion `get_rid` is told wrong; the card shows the input below, as before.
- Seen only with pretended calls and in the gallery. A real request of a real Linear was not tried.

## Design

- The line of a server stands under the title, before the consequences: quiet when it only reads, the first sentence in medium weight when it may write.
