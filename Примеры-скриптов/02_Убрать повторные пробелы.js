function Run() {
    var root = document.getElementById("fbw_body");
    var items = root.getElementsByTagName("P");
    var count = 0;
    function process(node) {
        if (node.nodeType === 3) {
            var next = node.nodeValue.replace(/ {2,}/g, " ");
            if (next !== node.nodeValue) {node.nodeValue = next; count++;}
        } else {
            for (var i=0; i<node.childNodes.length; i++) process(node.childNodes[i]);
        }
    }
    window.external.BeginUndoUnit(document, "Повторные пробелы");
    for (var i=0; i<items.length; i++) process(items[i]);
    window.external.EndUndoUnit(document);
    MsgBox("Исправлено фрагментов: " + count);
}
