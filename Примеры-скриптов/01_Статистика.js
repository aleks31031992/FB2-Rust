function Run() {
    var root = document.getElementById("fbw_body");
    var paragraphs = root.getElementsByTagName("P");
    var words = 0;
    for (var i = 0; i < paragraphs.length; ++i) {
        words += (paragraphs[i].innerText.match(/\S+/g) || []).length;
    }
    MsgBox("Абзацев и строк: " + paragraphs.length + "\nСлов: " + words);
}
