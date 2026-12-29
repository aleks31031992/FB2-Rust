#include <QApplication>
#include <QFile>
#include <QFileDialog>
#include <QMainWindow>
#include <QMenu>
#include <QAction>
#include <QMessageBox>
#include <QSaveFile>
#include <QTextEdit>

class MainWindow final : public QMainWindow {
public:
    MainWindow() {
        editor_ = new QTextEdit;
        editor_->setAcceptRichText(false);
        editor_->setPlaceholderText(QStringLiteral("Откройте FB2-файл для редактирования"));
        setCentralWidget(editor_);
        resize(1100, 760);
        setWindowTitle(QStringLiteral("FB2 Rust — Qt 6"));

        QMenu *menu = menuBar()->addMenu(QStringLiteral("Файл"));
        QAction *open_action = menu->addAction(QStringLiteral("Открыть…"));
        QAction *save_action = menu->addAction(QStringLiteral("Сохранить"));
        QAction *save_as_action = menu->addAction(QStringLiteral("Сохранить как…"));
        menu->addSeparator();
        QAction *quit_action = menu->addAction(QStringLiteral("Выход"));
        connect(open_action, &QAction::triggered, this, &MainWindow::open);
        connect(save_action, &QAction::triggered, this, &MainWindow::save);
        connect(save_as_action, &QAction::triggered, this, &MainWindow::save_as);
        connect(quit_action, &QAction::triggered, this, &QWidget::close);
    }

private:
    void open() {
        const QString path = QFileDialog::getOpenFileName(this, QStringLiteral("Открыть FB2"), QString(), QStringLiteral("FB2 (*.fb2);;Все файлы (*.*)"));
        if (path.isEmpty()) return;
        QFile file(path);
        if (!file.open(QIODevice::ReadOnly)) {
            QMessageBox::warning(this, QStringLiteral("Ошибка"), file.errorString());
            return;
        }
        editor_->setPlainText(QString::fromUtf8(file.readAll()));
        path_ = path;
        setWindowTitle(QStringLiteral("FB2 Rust — Qt 6 — %1").arg(path));
    }

    void save() {
        if (path_.isEmpty()) return save_as();
        write(path_);
    }

    void save_as() {
        const QString path = QFileDialog::getSaveFileName(this, QStringLiteral("Сохранить FB2"), QString(), QStringLiteral("FB2 (*.fb2);;Все файлы (*.*)"));
        if (path.isEmpty()) return;
        path_ = path;
        write(path);
    }

    void write(const QString &path) {
        QSaveFile file(path);
        if (!file.open(QIODevice::WriteOnly)) {
            QMessageBox::warning(this, QStringLiteral("Ошибка сохранения"), file.errorString());
            return;
        }
        file.write(editor_->toPlainText().toUtf8());
        if (!file.commit()) QMessageBox::warning(this, QStringLiteral("Ошибка сохранения"), file.errorString());
    }

    QTextEdit *editor_ = nullptr;
    QString path_;
};

int main(int argc, char **argv) {
    QApplication app(argc, argv);
    MainWindow window;
    window.show();
    return app.exec();
}
