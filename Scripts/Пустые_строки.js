// Вставлять интервалы только между обычными абзацами одной секции.
// Увеличьте минимум, чтобы пропускать короткие строки.
function Run() {
    const minimum = 1;
    let count = 0;
    const ordinary = p => p && p.nodeName === "P" && !p.className &&
        (p.innerText || "").replace(/[\s\u00a0]/g, "").length >= minimum &&
        p.getElementsByTagName("IMG").length === 0;
    for (const section of FBE.sections()) {
        const children = Array.from(section.children);
        for (let i = 0; i + 1 < children.length; i++) {
            const p = children[i];
            const next = children[i + 1];
            if (!ordinary(p) || !ordinary(next)) continue;
            const line = document.createElement("P");
            window.external.inflateBlock(line);
            section.insertBefore(line, next);
            count++;
        }
    }
    FBE.message("Добавлено пустых строк: " + count);
}
