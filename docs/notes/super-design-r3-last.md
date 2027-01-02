## Changelog
- In Kazakh the chat names the device after what was done, so "iPhone" keeps its small letter and the act is what you read first.
- The name of a button and the text an agent types stay as they are on the screen: a tap on "Settings" is no longer told as a tap on "Настройки".
- In the smallest window with the largest text the phone in the preview keeps its height: the line under it gets shorter instead of taking a second row.
- The words of a reply and its button Send stand on one line again.

## Design
- Only the words of Usta itself are translated in a deed (`Deed::own_words`): a device, an app Usta knows by its id, a way of a swipe, the hidden password. The name of an element, of a check, of a scenario and a typed text never are, also when they equal a word of the catalogue.
- A name from outside never begins a sentence that is raised to a capital: in Kazakh the device stands in brackets after the deed.
