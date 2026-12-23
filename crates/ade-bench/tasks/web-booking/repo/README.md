# Boat tours

The booking page of a small company with three boat tours. A static page without a framework and without packages.

```
node serve.mjs 8000
node --test
```

- `index.html`, `style.css`: the page
- `app.js`: what happens on the page
- `rules.js`: prices and checks, plain functions without the page, tested in `test/`
- `serve.mjs`: serves this folder on the given port of 127.0.0.1
- `docs/booking.md`: how the page has to work
