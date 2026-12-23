import { formatEuro, isBookableDate, isEmail, totalCents, TOURS } from "./rules.js";

const byId = (id) => document.getElementById(id);

function readForm() {
  return {
    name: byId("name").value,
    email: byId("email").value,
    tour: byId("tour").value,
    date: byId("date").value,
    adults: Number(byId("adults").value),
    children: Number(byId("children").value),
    lunch: byId("lunch").checked,
    note: byId("note").value,
  };
}

function showTotal() {
  byId("total").textContent = formatEuro(totalCents(readForm()));
}

function openReview() {
  const booking = readForm();
  const today = new Date().toISOString().slice(0, 10);
  if (!booking.name || !isEmail(booking.email) || !isBookableDate(booking.date, today)) {
    alert("Please check your entries");
    return;
  }
  byId("review-name").innerHTML = booking.name;
  byId("review-tour").innerHTML = TOURS[booking.tour].name;
  byId("review-total").innerHTML = byId("total").textContent;
  byId("form-view").hidden = true;
  byId("review").hidden = false;
}

byId("tour").addEventListener("change", showTotal);
byId("adults").addEventListener("change", showTotal);
byId("continue").addEventListener("click", openReview);
byId("back").addEventListener("click", () => location.reload());
