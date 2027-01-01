# Sessions that will collide

Two sessions that change the same lines are told on Home before the merge, with the places.

## Sub-features

- `collide-told`: names both sessions, the file and the number of places. Of several sessions in one folder it names the one whose edit of that file is not committed, else the one that edited it last; who was heard from last changes nothing.
- `collide-open`: opens both side by side.
- `collide-warn`: puts a note into both message boxes, the person sends it.
- `collide-hide`: puts it away until another file collides.
- `collide-file`: a sign in Changes for a file that another session edits too.

## How to get to it (user POV)

- The line stands on Home in the lane `Needs you`, on as many lines as it needs to name both sessions whole. The sign stands beside the file in Changes.

## Driving it with the driver

One picture: `scripts/play.sh feature collisions`.

Preconditions:

- Scene `collide`.

Steps:

- **Unfold.** Play `scripts/shots/collide-open.txt`. Files and places stand under the line.
- **Warn.** Play `scripts/shots/collide-warned.txt`. Nothing is sent, the notes wait in both boxes.
- **In Changes.** Play `scripts/shots/collide-changes.txt`. The file has its sign.

## Gotchas

- Generated files and other places of one file are quiet on purpose.
