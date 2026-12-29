#include <QApplication>
#include <QMainWindow>
#include <QTextEdit>

int main(int argc, char **argv) {
    QApplication app(argc, argv);
    QMainWindow window;
    QTextEdit editor(&window);
    editor.setAcceptRichText(false);
    editor.setPlaceholderText(QStringLiteral("FB2 Rust — Qt 6"));
    window.setCentralWidget(&editor);
    window.resize(1100, 760);
    window.setWindowTitle(QStringLiteral("FB2 Rust — Qt 6"));
    window.show();
    return app.exec();
}
