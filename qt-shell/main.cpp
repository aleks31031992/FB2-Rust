#include <QApplication>
#include <QFile>
#include <QFileDialog>
#include <QMainWindow>
#include <QMessageBox>
#include <QSaveFile>
#include <QTextEdit>

class MainWindow final : public QMainWindow {
public:
    MainWindow() {
        editor = new QTextEdit(this);
        editor->setAcceptRichText(false);
        editor->setPlaceholderText(QStringLiteral("Откройте FB2-файл для редактирования"));
        setCentralWidget(editor);
        resize(1100, 760);
        setWindowTitle(QStringLiteral("FB2 Rust — Qt 6"));
        auto *file = menuBar()->addMenu(QStringLiteral("Файл"));
        file->addAction(QStringLiteral("Открыть…"), this, &MainWindow::open);
        file->addAction(QStringLiteral("Сохранить"), this, &MainWindow::save);
        file->addAction(QStringLiteral("Сохранить как…"), this, &MainWindow::saveAs);
        file->addSeparator();
        file->addAction(QStringLiteral("Выход"), this, &QWidget::close);
    }
private:
    void open() {
        const auto path = QFileDialog::getOpenFileName(this, QStringLiteral("Открыть FB2"), {}, QStringLiteral("FB2 (*.fb2);;Все файлы (*.*)"));
        if (path.isEmpty()) return;
        QFile file(path);
        if (!file.open(QIODevice::ReadOnly)) { QMessageBox::warning(this, QStringLiteral("Ошибка"), file.errorString()); return; }
        editor->setPlainText(QString::fromUtf8(file.readAll()));
        current = path;
        setWindowTitle(QStringLiteral("FB2 Rust — Qt 6 — %1").arg(path));
    }
    void save() { if (current.isEmpty()) saveAs(); else write(current); }
    void saveAs() {
        const auto path = QFileDialog::getSaveFileName(this, QStringLiteral("Сохранить FB2"), {}, QStringLiteral("FB2 (*.fb2);;Все файлы (*.*)"));
        if (!path.isEmpty()) { current = path; write(path); }
    }
    void write(const QString &path) {
        QSaveFile file(path);
        if (!file.open(QIODevice::WriteOnly)) { QMessageBox::warning(this, QStringLiteral("Ошибка сохранения"), file.errorString()); return; }
        file.write(editor->toPlainText().toUtf8());
        if (!file.commit()) QMessageBox::warning(this, QStringLiteral("Ошибка сохранения"), file.errorString());
    }
    QTextEdit *editor{};
    QString current;
};

int main(int argc, char **argv) {
    QApplication app(argc, argv);
    MainWindow window;
    window.show();
    return app.exec();
}
