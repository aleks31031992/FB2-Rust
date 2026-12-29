// Вставлять интервалы только между обычными абзацами одной секции.
// Увеличьте минимум, чтобы пропускать короткие строки.
function Run() {
    const minimum = 1;
    let count = 0;
    const ordinary = p => p && p.nodeName === "P" && !p.className &&
        p.innerText.trim().length >= minimum;
    for (const section of FBE.sections()) {
        for (const p of Array.from(section.children)) {
            const next = p.nextElementSibling;
            if (!ordinary(p) || !ordinary(next)) continue;
            const line = document.createElement("P");
            window.external.inflateBlock(line);
            section.insertBefore(line, next);
            count++;
        }
    }
    FBE.message("Добавлено пустых строк: " + count);
}
