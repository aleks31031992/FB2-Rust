#include <QApplication>
#include <QFile>
#include <QFileDialog>
#include <QMainWindow>
#include <QMessageBox>
#include <QSaveFile>
#include <QTextEdit>
#include <QTreeWidget>
#include <QSplitter>
#include <QRegularExpression>

class MainWindow final : public QMainWindow {
public:
    MainWindow() {
        tree = new QTreeWidget(this);
        tree->setHeaderLabel(QStringLiteral("Секции"));
        tree->setMinimumWidth(240);
        editor = new QTextEdit(this);
        editor->setAcceptRichText(false);
        editor->setPlaceholderText(QStringLiteral("Откройте FB2-файл для редактирования"));
        auto *splitter = new QSplitter(this);
        splitter->addWidget(tree);
        splitter->addWidget(editor);
        splitter->setStretchFactor(1, 1);
        setCentralWidget(splitter);
        resize(1100, 760);
        setWindowTitle(QStringLiteral("FB2 Rust — Qt 6"));
        auto *file = menuBar()->addMenu(QStringLiteral("Файл"));
        file->addAction(QStringLiteral("Открыть…"), this, &MainWindow::open);
        file->addAction(QStringLiteral("Сохранить"), this, &MainWindow::save);
        file->addAction(QStringLiteral("Сохранить как…"), this, &MainWindow::saveAs);
        file->addSeparator();
        file->addAction(QStringLiteral("Выход"), this, &QWidget::close);
        connect(tree, &QTreeWidget::currentItemChanged, this, [this](QTreeWidgetItem *item) {
            if (!item) return;
            QTextCursor cursor(editor->document()->findBlockByLineNumber(item->data(0, Qt::UserRole).toInt()));
            editor->setTextCursor(cursor);
        });
    }
private:
    void open() {
        const auto path = QFileDialog::getOpenFileName(this, QStringLiteral("Открыть FB2"), {}, QStringLiteral("FB2 (*.fb2);;Все файлы (*.*)"));
        if (path.isEmpty()) return;
        QFile file(path);
        if (!file.open(QIODevice::ReadOnly)) { QMessageBox::warning(this, QStringLiteral("Ошибка"), file.errorString()); return; }
        editor->setPlainText(QString::fromUtf8(file.readAll()));
        rebuildTree();
        current = path;
        setWindowTitle(QStringLiteral("FB2 Rust — Qt 6 — %1").arg(path));
    }

    void rebuildTree() {
        tree->clear();
        const auto text = editor->toPlainText();
        QRegularExpression section(QStringLiteral("<section\\b"), QRegularExpression::CaseInsensitiveOption);
        auto it = section.globalMatch(text);
        int number = 1;
        while (it.hasNext()) {
            const auto match = it.next();
            auto *item = new QTreeWidgetItem(tree, {QStringLiteral("Секция %1").arg(number++)});
            item->setData(0, Qt::UserRole, text.left(match.capturedStart()).count('\n'));
        }
        if (tree->topLevelItemCount() == 0)
            new QTreeWidgetItem(tree, {QStringLiteral("Текст документа")});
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
    QTreeWidget *tree{};
    QString current;
};

int main(int argc, char **argv) {
    QApplication app(argc, argv);
    MainWindow window;
    window.show();
    return app.exec();
}
