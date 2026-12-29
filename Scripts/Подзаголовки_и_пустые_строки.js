// Разметка подзаголовков и добавление пустых строк.
// Переносимый вариант для FB2-Rust: без ActiveX и window.external.BeginUndoUnit.
function Run() {
    var subtitles = 0;
    var added = 0;
    var existing = 0;

    // В модели редактора subtitle представлен как P с классом subtitle.
    for (var p of Array.from(document.getElementsByTagName("P"))) {
        if (p.className == "subtitle") {
            p.className = "";
            subtitles++;
        }
    }

    function ordinary(p) {
        return p && p.nodeName == "P" && !p.className &&
            (p.innerText || "").replace(/[\\s\\u00a0]/g, "").length > 0 &&
            p.getElementsByTagName("IMG").length == 0;
    }

    function emptyLine(p) {
        return p && p.nodeName == "P" && !p.className &&
            (p.innerText || "").replace(/[\\s\\u00a0]/g, "").length == 0 &&
            p.getElementsByTagName("IMG").length == 0;
    }

    for (var section of FBE.sections()) {
        var children = Array.from(section.children);
        for (var i = 0; i + 1 < children.length; i++) {
            var a = children[i];
            var b = children[i + 1];
            if (!ordinary(a) || !b || b.className == "subtitle") continue;
            if (emptyLine(b)) {
                existing++;
            } else if (ordinary(b)) {
                var line = document.createElement("P");
                window.external.inflateBlock(line);
                section.insertBefore(line, b);
                added++;
            }
        }
    }

    FBE.message("Подзаголовков преобразовано: " + subtitles +
        "\\nПустых строк добавлено: " + added +
        "\\nПустых строк уже было: " + existing);
}
