# The booking page

A visitor fills in the form, looks at a summary, goes back if something is wrong, and books. The page never loads anything and never sends anything; everything happens in the browser. It has to work in the current Google Chrome.

The ids and texts in this document are fixed, letter by letter. How the page looks is free, except where this document says something about it.

## Three views

| Id | View |
| - | - |
| `form-view` | the form with the total and the button Continue |
| `review` | the summary |
| `done` | the thanks after booking |

Exactly one of them is on the screen, the form at the start. The other two are not visible and cannot be reached with the keyboard.

## The form

The fields stand in this order. The id is the id of the control itself. The label is visible on the page and is, exactly as written here, the name that a screen reader reads for the control.

| Label | Id | Control | At the start |
| - | - | - | - |
| Full name | `name` | text input | empty |
| Email | `email` | email input | empty |
| Tour | `tour` | select with the values `harbour`, `island` and `sunset`, and an empty first value | nothing chosen |
| Date | `date` | date input | empty |
| Adults | `adults` | number input | 1 |
| Children | `children` | number input | 0 |
| Packed lunch | `lunch` | checkbox | not checked |
| Message | `note` | textarea | empty |

Below them stand the total, id `total`, and the button Continue, id `continue`.

There is no packed lunch on the harbour tour. While the harbour tour or no tour is chosen the checkbox is disabled and not checked. When one of the other tours is chosen it can be used; after a change from the harbour tour to another one it starts unchecked, and a change between the island tour and the sunset tour leaves it as it is.

## The total

| Tour | Name on the page | Adult | Child |
| - | - | - | - |
| `harbour` | Harbour tour | 18.50 | 9.00 |
| `island` | Island tour | 42.00 | 21.00 |
| `sunset` | Sunset tour | 35.00 | 17.50 |

- On a Saturday or a Sunday every adult costs 4.00 more and every child 2.00 more. The date in the field counts, also if it is a date that cannot be booked. Without a date there is nothing to add.
- From 8 people on, adults and children together, all tickets are 10% cheaper, the weekend addition included. The lunch is not a ticket.
- A packed lunch costs 8.50 for every person, adult or child. The checkbox orders it for everybody.

`total` contains the amount and nothing else, in the form `€149.65`: the euro sign, no space, always two decimals with a point.

The total follows every change of every field at once, while the visitor is typing and not only when the field is left. It is `€0.00` as long as no tour is chosen or the numbers of people cannot be booked by the rules below. A screen reader reads out the new amount: `total` is a polite live region.

## Checking the fields

| Field | Rule | Message |
| - | - | - |
| Full name | at least 2 characters, spaces at the beginning and the end not counted | `Enter your full name` |
| Email | something before one `@`, and after it a name with a dot in the middle, such as `ann@example.org`; no spaces. `ann`, `ann@example` and `a@b@example.org` are wrong. | `Enter a valid email address` |
| Tour | a tour is chosen | `Choose a tour` |
| Date | a date is given | `Choose a date` |
| | tomorrow or later | `Choose a date from tomorrow on` |
| | at most 90 days after today; the 90th day itself can be booked | `Choose a date within the next 90 days` |
| Adults | a whole number from 1 to 12 | `Enter 1 to 12 adults` |
| Children | a whole number from 0 to 11; an empty field is wrong | `Enter 0 to 11 children` |
| | if both numbers are right: adults and children together at most 12 | `A boat takes at most 12 people` |
| Message | may be empty; at most 200 characters. The field takes longer texts, they are not cut off. | `Use at most 200 characters` |

All days are days in the time zone of the visitor. Today is the day on the calendar at the visitor's wall.

Continue checks all fields.

- If everything is right the summary opens.
- If something is wrong the form stays, every wrong field shows its message, and the first wrong field from the top gets the focus.

Before Continue was pressed for the first time there are no messages, whatever is typed. After that, every change of a field checks this field again at once, while the visitor is typing: its message appears, changes or goes away. Adults and Children are always checked together, because one can make the other wrong.

A message stands in an element of its own whose id is the id of the field with `-error` behind it, for example `email-error`. The element contains the message and nothing else. Without a message the element is empty, not visible or not there. A field with a message has `aria-invalid="true"` and names the element of the message in `aria-describedby`; a field without a message does not have `aria-invalid="true"`. The messages are the only ones: no dialogs and no bubbles of the browser.

## The summary

The title `Check your booking` has the id `review-title` and gets the focus when the summary opens. The values stand in elements with these ids. Every element contains the value and nothing else; what the value means stands next to it.

| Id | Value |
| - | - |
| `review-name` | the name without spaces at the beginning and the end |
| `review-email` | the email address |
| `review-tour` | the name of the tour from the table above, `Island tour` |
| `review-date` | the date in this form: `Saturday, 9 May 2026` |
| `review-people` | `1 adult`, `2 adults`, `2 adults, 1 child` or `1 adult, 3 children`; without children only the adults |
| `review-lunch` | `Yes` or `No` |
| `review-note` | the message without spaces and empty lines at the beginning and the end, with its line breaks; `None` if there is nothing |
| `review-total` | the total, in the same form as in the form |

What the visitor has typed appears as it was typed. A name such as `Ann <b>Lee</b>` is shown with all its characters.

Two buttons follow: `Back` with the id `back`, and `Book now` with the id `book`.

**Back** opens the form again. Every field holds what the visitor had left in it, the total is right, there are no messages, and the field Full name has the focus. The Back button of the browser does the same as this button while the summary is open. Continue works again afterwards, as often as the visitor likes.

**Book now** opens the last view.

## The thanks

The title with the id `done-title` says `Thank you, Ann Lee!` with the name from the summary, and gets the focus. Below it, the element `done-text` says `We will write to ann@example.org.` with the email address from the summary.

The button `New booking` with the id `new` opens the form as it was at the start: all fields as in the table above, total `€0.00`, no messages until Continue is pressed again, focus in the field Full name. What the Back button of the browser does after Book now is not defined.

## Keyboard and small screens

- Everything works without a mouse. Tab goes through the form in the order of the table and then to Continue; a disabled Packed lunch is left out. In the summary Tab goes from the title to Back and then to Book now.
- Continue, Back, Book now and New booking are buttons that react to Enter and to Space. Enter in the fields Full name and Email does the same as Continue.
- The control that has the focus after the Tab key shows it with a solid CSS `outline` at least 2 pixels wide. This is true for every field and every button.
- On a phone with a screen 360 pixels wide no view is wider than 360 CSS pixels: nothing has to be scrolled sideways and the page is not shown smaller to make it fit. This is also true with all messages on the screen, and however long a word is that the visitor has typed.
