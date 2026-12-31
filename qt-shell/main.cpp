#include <QAction>
#include <QApplication>
#include <QCloseEvent>
#include <QFile>
#include <QFileDialog>
#include <QInputDialog>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QMainWindow>
#include <QMenu>
#include <QMenuBar>
#include <QMessageBox>
#include <QRegularExpression>
#include <QSaveFile>
#include <QSplitter>
#include <QTextEdit>
#include <QTextBlock>
#include <QTreeWidget>

extern "C" char *fb2_rust_render(const char *xml);
extern "C" char *fb2_rust_outline(const char *xml);
extern "C" char *fb2_rust_update(const char *xml, const char *text);
extern "C" void fb2_rust_string_free(char *value);

class MainWindow final : public QMainWindow {
public:
    MainWindow() {
        tree_ = new QTreeWidget;
        tree_->setHeaderLabel(QStringLiteral("Секции"));
        tree_->setMinimumWidth(240);
        editor_ = new QTextEdit;
        editor_->setAcceptRichText(false);

        auto *splitter = new QSplitter;
        splitter->addWidget(tree_);
        splitter->addWidget(editor_);
        splitter->setStretchFactor(1, 1);
        setCentralWidget(splitter);
        resize(1100, 760);
        setWindowTitle(QStringLiteral("FB2 Rust — Qt 6"));

        QMenu *menu = menuBar()->addMenu(QStringLiteral("Файл"));
        add(menu, QStringLiteral("Открыть…"), QKeySequence::Open, &MainWindow::open);
        add(menu, QStringLiteral("Сохранить"), QKeySequence::Save, &MainWindow::save);
        add(menu, QStringLiteral("Сохранить как…"), QKeySequence::SaveAs, &MainWindow::saveAs);
        add(menu, QStringLiteral("Найти…"), QKeySequence::Find, &MainWindow::findText);
        menu->addSeparator();
        QAction *quit = menu->addAction(QStringLiteral("Выход"));
        quit->setShortcut(QKeySequence::Quit);
        connect(quit, &QAction::triggered, this, [this] { close(); });
        connect(editor_, &QTextEdit::textChanged, this, [this] { dirty_ = true; });
        connect(tree_, &QTreeWidget::currentItemChanged, this, [this](QTreeWidgetItem *item) {
            if (item) editor_->setTextCursor(QTextCursor(editor_->document()->findBlockByLineNumber(item->data(0, Qt::UserRole).toInt())));
        });
    }

protected:
    void closeEvent(QCloseEvent *event) override {
        if (!dirty_) { event->accept(); return; }
        const auto choice = QMessageBox::question(this, QStringLiteral("Сохранение"), QStringLiteral("Сохранить изменения?"),
            QMessageBox::Save | QMessageBox::Discard | QMessageBox::Cancel);
        if (choice == QMessageBox::Save) { save(); if (dirty_) event->ignore(); else event->accept(); }
        else if (choice == QMessageBox::Discard) event->accept();
        else event->ignore();
    }

private:
    void add(QMenu *menu, const QString &label, QKeySequence shortcut, void (MainWindow::*slot)()) {
        QAction *action = menu->addAction(label);
        action->setShortcut(shortcut);
        connect(action, &QAction::triggered, this, slot);
    }

    void open() {
        const QString path = QFileDialog::getOpenFileName(this, QStringLiteral("Открыть FB2"), QString(), QStringLiteral("FB2 (*.fb2);;Все файлы (*.*)"));
        if (path.isEmpty()) return;
        QFile file(path);
        if (!file.open(QIODevice::ReadOnly)) { QMessageBox::warning(this, QStringLiteral("Ошибка"), file.errorString()); return; }
        xml_ = QString::fromUtf8(file.readAll());
        char *rendered = fb2_rust_render(xml_.toUtf8().constData());
        if (!rendered) { QMessageBox::warning(this, QStringLiteral("Ошибка FB2"), QStringLiteral("Не удалось прочитать структуру книги")); return; }
        editor_->setPlainText(QString::fromUtf8(rendered));
        fb2_rust_string_free(rendered);
        rebuildTree();
        path_ = path;
        dirty_ = false;
        setWindowTitle(QStringLiteral("FB2 Rust — Qt 6 — %1").arg(path));
    }

    void save() { if (path_.isEmpty()) saveAs(); else write(path_); }
    void saveAs() {
        const QString path = QFileDialog::getSaveFileName(this, QStringLiteral("Сохранить FB2"), QString(), QStringLiteral("FB2 (*.fb2);;Все файлы (*.*)"));
        if (!path.isEmpty()) { path_ = path; write(path); }
    }
    void write(const QString &path) {
        const QByteArray xml_bytes = xml_.toUtf8();
        const QByteArray text_bytes = editor_->toPlainText().toUtf8();
        char *updated = fb2_rust_update(xml_bytes.constData(), text_bytes.constData());
        if (!updated) { QMessageBox::warning(this, QStringLiteral("Ошибка сохранения"), QStringLiteral("Число или порядок блоков изменились. Сохранение отменено.")); return; }
        const QString updated_xml = QString::fromUtf8(updated);
        QSaveFile file(path);
        if (!file.open(QIODevice::WriteOnly)) { fb2_rust_string_free(updated); QMessageBox::warning(this, QStringLiteral("Ошибка сохранения"), file.errorString()); return; }
        file.write(updated);
        fb2_rust_string_free(updated);
        if (!file.commit()) QMessageBox::warning(this, QStringLiteral("Ошибка сохранения"), file.errorString());
        else { xml_ = updated_xml; dirty_ = false; }
    }
    void findText() {
        bool ok = false;
        const QString needle = QInputDialog::getText(this, QStringLiteral("Найти"), QStringLiteral("Текст:"), QLineEdit::Normal, lastFind_, &ok);
        if (!ok || needle.isEmpty()) return;
        lastFind_ = needle;
        if (!editor_->find(needle)) { editor_->moveCursor(QTextCursor::Start); editor_->find(needle); }
    }
    void rebuildTree() {
        tree_->clear();
        const QByteArray source = xml_.toUtf8();
        char *raw = fb2_rust_outline(source.constData());
        if (!raw) return;
        const auto outline = QJsonDocument::fromJson(QByteArray(raw)).array();
        fb2_rust_string_free(raw);
        QVector<QTreeWidgetItem *> levels;
        for (const auto &value : outline) {
            const auto object = value.toObject();
            const int depth = qBound(1, object.value("depth").toInt(), 64);
            auto *item = new QTreeWidgetItem;
            item->setText(0, object.value("title").toString().trimmed());
            item->setData(0, Qt::UserRole, object.value("index").toInt());
            if (depth == 1) tree_->addTopLevelItem(item);
            else if (levels.size() >= depth - 1 && levels[depth - 2]) levels[depth - 2]->addChild(item);
            else tree_->addTopLevelItem(item);
            if (levels.size() < depth) levels.resize(depth);
            levels[depth - 1] = item;
            for (int i = depth; i < levels.size(); ++i) levels[i] = nullptr;
        }
    }

    QTreeWidget *tree_ = nullptr;
    QTextEdit *editor_ = nullptr;
    QString path_;
    QString xml_;
    QString lastFind_;
    bool dirty_ = false;
};

int main(int argc, char **argv) {
    QApplication app(argc, argv);
    MainWindow window;
    window.show();
    return app.exec();
}
