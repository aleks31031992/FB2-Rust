// FB2 Rust · API v1. Правит текст, не заменяя теги и адреса ссылок.
function Run() {
    const count = FBE.replace(/ {2,}/g, " ");
    FBE.message("Исправлено фрагментов: " + count);
}
