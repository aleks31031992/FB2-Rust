// Начальный этап: 1 — объединение, 2 — названия, 3 — примечания, 4 — шапки.
// Если таблица одна, сразу перейти к названиям.
function Run() {
    const tables = document.body.getElementsByTagName("DIV").filter(n => n.className === "table");
    FBE.reviewTables(tables.length === 1 ? 2 : 1);
}
