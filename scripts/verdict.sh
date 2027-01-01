#!/bin/sh
set -eu

kinds="unmet edge harm test rule map dead proof style"
said='
  "head: " + .headRefOid,
  "fork: " + (.isCrossRepository | tostring),
  (if .isCrossRepository then empty else .body end),
  ([.comments[] | {at: .createdAt, by: .authorAssociation, body}]
    + [.reviews[] | {at: .submittedAt, by: .authorAssociation, body}]
    | sort_by(.at) | .[]
    | select(.by == "OWNER" or .by == "MEMBER" or .by == "COLLABORATOR")
    | .body)'

usage() {
  echo "usage: verdict.sh <pr>               the verdicts of the review at a pull request; fails while none of them stands" >&2
  echo "       verdict.sh --findings [<pr>…] what the reviews found, one line each; without a number the last 30 merged into beta" >&2
  exit 2
}

text_of() {
  gh pr view "$1" --json headRefOid,isCrossRepository,body,comments,reviews --jq "$said"
}

judged() {
  awk -v pr="$1" -v wanted="$2" -v kinds="$kinds" '
    function says(why) { print "PR " pr ": " why > "/dev/stderr"; stands = 0 }
    function value(block, name,    at, found) {
      found = ""
      for (at = 1; at <= lines[block]; at++)
        if (index(line[block, at], name ": ") == 1) found = substr(line[block, at], length(name) + 3)
      return found
    }
    function is_commit(text) { return length(text) >= 7 && text !~ /[^0-9a-f]/ }
    function finding(text,    part, parts, at) {
      parts = split(text, part, " [|] ")
      if (parts < 5 || part[1] !~ /^[RO][0-9]+$/) return 0
      id = part[1]; kind = part[2]; where = part[3]; state = part[parts]
      said = part[4]
      for (at = 5; at < parts; at++) said = said " | " part[at]
      return 1
    }
    function counted(block, name, listed) {
      if (value(block, name) == "") says("the verdict has no line \"" name ": <number>\"")
      else if (value(block, name) != listed "") says("it counts " value(block, name) " " name " and lists " listed)
    }
    function weighed(block,    at, text, required, optional, open, fixed) {
      required = 0; optional = 0; open = ""; fixed = 0
      if (value(block, "reviewer") == "") says("the verdict names no reviewer")
      if (value(block, "author") == "") says("the verdict names no author")
      else if (tolower(value(block, "reviewer")) == tolower(value(block, "author")))
        says("the reviewer is the author: " value(block, "reviewer"))
      for (at = 1; at <= lines[block]; at++) {
        text = line[block, at]
        if (text == "" || text ~ /^(read|reviewer|author|required|optional): /) continue
        if (!finding(text)) { says("a line the form does not know: " text); continue }
        if (index(" " kinds " ", " " kind " ") == 0) says(id " has a kind the form does not know: " kind)
        if (index(state, "fixed ") == 1) { if (!is_commit(substr(state, 7))) says(id " is fixed in no commit: " state) }
        else if (state != "open" && state != "left") says(id " is neither open, left nor fixed <commit>: " state)
        if (id ~ /^O/) { optional++; continue }
        required++
        if (state == "left") says(id " is required: it is fixed or open, never left")
        if (state == "open") open = open " " id
        if (index(state, "fixed ") == 1) fixed++
      }
      counted(block, "required", required)
      counted(block, "optional", optional)
      if (open != "") says("required and open:" open)
      return required " required, " fixed " fixed, " optional " optional"
    }
    NR == 1 { head = substr($0, 7); next }
    NR == 2 { from_a_fork = $0 == "fork: true"; next }
    { sub(/[ \t\r]+$/, "") }
    !inside && $0 == "```verdict" { inside = 1; blocks++; lines[blocks] = 0; next }
    inside && $0 == "```" { inside = 0; next }
    inside { line[blocks, ++lines[blocks]] = $0 }
    END {
      stands = 1
      for (block = 1; block <= blocks; block++) {
        read = value(block, "read")
        if (is_commit(read) && index(head, read) == 1) chosen = block
      }
      if (wanted == "findings") {
        if (!chosen) chosen = blocks
        for (at = 1; at <= lines[chosen]; at++)
          if (finding(line[chosen, at])) printf "%s\t%s\t%s\t%s\t%s\t%s\n", pr, id, kind, state, where, said
        if (!blocks) print "PR " pr ": no verdict" > "/dev/stderr"
        exit 0
      }
      for (block = 1; block <= blocks; block++) {
        print "```verdict"
        for (at = 1; at <= lines[block]; at++) print line[block, at]
        print "```"
      }
      if (!blocks && from_a_fork) says("no verdict of a review stands at it: the description of a pull request from a fork is not read, nor the words of somebody who may not write to the repository")
      else if (!blocks) says("no verdict of a review stands at it")
      else if (!chosen) says("the verdict read " value(blocks, "read") ", the head is " substr(head, 1, 7) ": a commit after a review is reviewed again")
      else {
        sum = weighed(chosen)
        if (stands) print "PR " pr ": reviewed at " value(chosen, "read") " by " value(chosen, "reviewer") ", " sum
      }
      exit !stands
    }'
}

[ $# -ge 1 ] || usage
case "$1" in
--findings)
  shift
  if [ $# -eq 0 ]; then
    merged="$(gh pr list --state merged --base beta --limit 30 --json number --jq '.[].number')" || {
      echo "the merged pull requests cannot be read" >&2
      exit 2
    }
    set -- $merged
  fi
  unread=0
  for pr in "$@"; do
    if text="$(text_of "$pr")"; then
      printf '%s\n' "$text" | judged "$pr" findings
    else
      echo "PR $pr cannot be read" >&2
      unread=2
    fi
  done
  exit "$unread"
  ;;
-*) usage ;;
*)
  [ $# -eq 1 ] || usage
  text="$(text_of "$1")" || { echo "PR $1 cannot be read" >&2; exit 2; }
  printf '%s\n' "$text" | judged "$1" verdict
  ;;
esac
