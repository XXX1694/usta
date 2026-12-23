import {
  findErrors,
  formatDay,
  formatEuro,
  formatPeople,
  localDay,
  totalCents,
  TOURS,
} from "./rules.js";

const VIEWS = ["form-view", "review", "done"];
const CHECKED = ["name", "email", "tour", "date", "adults", "children", "note"];
const CHECKED_TOGETHER = { adults: ["adults", "children"], children: ["adults", "children"] };

const byId = (id) => document.getElementById(id);
const form = byId("booking");

let continuePressed = false;
let openView = "form-view";

function readForm() {
  return {
    name: byId("name").value,
    email: byId("email").value,
    tour: byId("tour").value,
    date: byId("date").value,
    adults: byId("adults").value,
    children: byId("children").value,
    lunch: byId("lunch").checked,
    note: byId("note").value,
  };
}

function showView(id, focusId) {
  openView = id;
  for (const view of VIEWS) {
    byId(view).hidden = view !== id;
  }
  byId(focusId).focus();
  window.scrollTo(0, 0);
}

function showTotal() {
  const amount = formatEuro(totalCents(readForm()));
  if (byId("total").textContent !== amount) {
    byId("total").textContent = amount;
  }
}

function followTour() {
  const lunch = byId("lunch");
  lunch.disabled = !TOURS[byId("tour").value]?.lunch;
  if (lunch.disabled) {
    lunch.checked = false;
  }
}

function showError(id, text) {
  const field = byId(id);
  const message = byId(`${id}-error`);
  message.textContent = text;
  message.hidden = text === "";
  if (text) {
    field.setAttribute("aria-invalid", "true");
    field.setAttribute("aria-describedby", message.id);
  } else {
    field.removeAttribute("aria-invalid");
    field.removeAttribute("aria-describedby");
  }
}

function showErrors(ids) {
  const errors = findErrors(readForm(), localDay(new Date()));
  for (const id of ids) {
    showError(id, errors[id]);
  }
  return ids.filter((id) => errors[id]);
}

function followField(event) {
  followTour();
  showTotal();
  const { id } = event.target;
  if (continuePressed && CHECKED.includes(id)) {
    showErrors(CHECKED_TOGETHER[id] ?? [id]);
  }
}

function fillReview(booking) {
  const values = {
    name: booking.name.trim(),
    email: booking.email,
    tour: TOURS[booking.tour].name,
    date: formatDay(booking.date),
    people: formatPeople(Number(booking.adults), Number(booking.children)),
    lunch: booking.lunch ? "Yes" : "No",
    note: booking.note.trim() || "None",
    total: formatEuro(totalCents(booking)),
  };
  for (const [id, value] of Object.entries(values)) {
    byId(`review-${id}`).textContent = value;
  }
}

function openReview(event) {
  event.preventDefault();
  continuePressed = true;
  const [firstWrong] = showErrors(CHECKED);
  if (firstWrong) {
    byId(firstWrong).focus();
    return;
  }
  fillReview(readForm());
  history.pushState({ view: "review" }, "");
  showView("review", "review-title");
}

function leaveReview() {
  if (openView === "review") {
    showView("form-view", "name");
  }
}

function book() {
  const { name, email } = readForm();
  byId("done-title").textContent = `Thank you, ${name.trim()}!`;
  byId("done-text").textContent = `We will write to ${email}.`;
  history.replaceState({ view: "done" }, "");
  showView("done", "done-title");
}

function startAgain() {
  form.reset();
  continuePressed = false;
  for (const id of CHECKED) {
    showError(id, "");
  }
  followTour();
  showTotal();
  showView("form-view", "name");
}

form.addEventListener("submit", openReview);
form.addEventListener("input", followField);
form.addEventListener("change", followField);
byId("back").addEventListener("click", () => history.back());
window.addEventListener("popstate", leaveReview);
byId("book").addEventListener("click", book);
byId("new").addEventListener("click", startAgain);

followTour();
showTotal();
