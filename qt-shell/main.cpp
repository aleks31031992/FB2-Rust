#include <QApplication>
#include <QFile>
#include <QFileDialog>
#include <QMainWindow>
#include <QMessageBox>
#include <QSaveFile>
#include <QTextEdit>
#include <QTextCursor>
#include <QLineEdit>
#include <QTreeWidget>
#include <QSplitter>
#include <QRegularExpression>
#include <QInputDialog>
#include <QCloseEvent>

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
        auto *find = file->addAction(QStringLiteral("Найти…"));
        find->setShortcut(QKeySequence::Find);
        connect(find, &QAction::triggered, this, &MainWindow::findText);
        file->addSeparator();
        file->addAction(QStringLiteral("Выход"), this, &QWidget::close);
        connect(editor, &QTextEdit::textChanged, this, [this] { dirty = true; });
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
        dirty = false;
        rebuildTree();
        current = path;
        setWindowTitle(QStringLiteral("FB2 Rust — Qt 6 — %1").arg(path));
    }

    void findText() {
        bool ok = false;
        const auto needle = QInputDialog::getText(this, QStringLiteral("Найти"),
            QStringLiteral("Текст:"), QLineEdit::Normal, lastFind, &ok);
        if (!ok || needle.isEmpty()) return;
        lastFind = needle;
        if (!editor->find(needle)) {
            editor->moveCursor(QTextCursor::Start);
            editor->find(needle);
        }
    }

    void rebuildTree() {
        tree->clear();
        const auto text = editor->toPlainText();
        QRegularExpression section(QStringLiteral("<section\\b"), QRegularExpression::CaseInsensitiveOption);
        auto it = section.globalMatch(text);
        int number = 1;
        while (it.hasNext()) {
            const auto match = it.next();
            auto *item = new QTreeWidgetItem();
            item->setText(0, QStringLiteral("Секция %1").arg(number++));
            tree->addTopLevelItem(item);
            item->setData(0, Qt::UserRole, text.left(match.capturedStart()).count('\n'));
        }
        if (tree->topLevelItemCount() == 0) {
            auto *item = new QTreeWidgetItem();
            item->setText(0, QStringLiteral("Текст документа"));
            tree->addTopLevelItem(item);
        }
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
        else dirty = false;
    }

    void closeEvent(QCloseEvent *event) override {
        if (!dirty) { event->accept(); return; }
        const auto answer = QMessageBox::question(this, QStringLiteral("Сохранение"),
            QStringLiteral("Сохранить изменения?"), QMessageBox::Save | QMessageBox::Discard | QMessageBox::Cancel);
        if (answer == QMessageBox::Save) { save(); event->accept(); }
        else if (answer == QMessageBox::Discard) event->accept();
        else event->ignore();
    }
    QTextEdit *editor{};
    QTreeWidget *tree{};
    QString current;
    QString lastFind;
    bool dirty = false;
};

int main(int argc, char **argv) {
    QApplication app(argc, argv);
    MainWindow window;
    window.show();
    return app.exec();
}
