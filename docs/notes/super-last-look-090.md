## Changelog

### Fixed

- Closing Usta while a task of the queue waits for your limit to reset asks first, as it does for any task that waits. The queue used to stop without a word, and nothing went on at the promised hour.
- A settings file that cannot be read keeps Usta from updating by itself.
