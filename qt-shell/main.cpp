#include <QAction>
#include <algorithm>
#include <QApplication>
#include <QDate>
#include <QCloseEvent>
#include <QFile>
#include <QFileInfo>
#include <QFileIconProvider>
#include <QIcon>
#include <QDir>
#include <QFileDialog>
#include <QInputDialog>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QToolBar>
#include <QToolButton>
#include <QStyle>
#include <QDockWidget>
#include <QDialog>
#include <QDialogButtonBox>
#include <QDesktopServices>
#include <QFormLayout>
#include <QFrame>
#include <QPaintEvent>
#include <QPainter>
#include <QPen>
#include <QLineEdit>
#include <QComboBox>
#include <QCheckBox>
#include <QMimeDatabase>
#include <QStringList>
#include <QPlainTextEdit>
#include <QColor>
#include <QColorDialog>
#include <QTextBlockFormat>
#include <QTextCharFormat>
#include <QTextImageFormat>
#include <QImage>
#include <QTextDocument>
#include <QFont>
#include <QPushButton>
#include <QHBoxLayout>
#include <QVBoxLayout>
#include <QUrl>
#include <QTabWidget>
#include <QLabel>
#include <QStatusBar>
#include <QMainWindow>
#include <QMenu>
#include <QMenuBar>
#include <QMessageBox>
#include <QMouseEvent>
#include <QRegularExpression>
#include <QSaveFile>
#include <QSplitter>
#include <QWidget>
#include <QAbstractItemView>
#include <QTextEdit>
#include <QTextBlock>
#include <QTreeWidget>
#include <QTreeWidgetItemIterator>
#include <QListWidget>
#include <QUuid>
#include <QTableWidget>
#include <QTableWidgetItem>
#include <QHeaderView>
#include <QSignalBlocker>
#include <QGridLayout>
#include <QGroupBox>
#include <QPair>
#include <QVector>
#include <QStackedWidget>
#include <QSyntaxHighlighter>
#include <QFontDatabase>
#include <QSpinBox>
#include <QHash>
#include <QSet>
#include <QScrollArea>
#include <QSettings>
#include <QTimer>
#include <atomic>
#include <functional>
#include <memory>
#include <thread>
#include <utility>
#ifdef Q_OS_WIN
#include <Windows.h>
#include <spellcheck.h>
#include <wrl/client.h>
#endif

extern "C" char *fb2_rust_render(const char *xml);
extern "C" char *fb2_rust_validate(const char *xml);
extern "C" char *fb2_rust_outline(const char *xml);
extern "C" char *fb2_rust_block_info(const char *xml);
extern "C" char *fb2_rust_document_stats(const char *xml);
extern "C" char *fb2_rust_image_data(const char *xml, const char *reference);
extern "C" char *fb2_rust_image_list(const char *xml);
extern "C" char *fb2_rust_attachment_list(const char *xml);
extern "C" char *fb2_rust_attachment_edit(const char *xml, size_t index, const char *new_id);
extern "C" char *fb2_rust_set_image(const char *xml, size_t block_index, const char *id);
extern "C" char *fb2_rust_embed_image(const char *xml, size_t block_index, const char *id, const char *content_type, const char *encoded_data);
extern "C" char *fb2_rust_insert_image(const char *xml, size_t block_index, const char *id, const char *content_type, const char *encoded_data);
extern "C" char *fb2_rust_insert_section_image(const char *xml, size_t block_index, const char *id, const char *content_type, const char *encoded_data);
extern "C" char *fb2_rust_insert_inline_image(const char *xml, size_t block_index, size_t char_position, const char *id, const char *content_type, const char *encoded_data);
extern "C" char *fb2_rust_add_binary(const char *xml, const char *id, const char *content_type, const char *encoded_data);
extern "C" char *fb2_rust_table_data(const char *xml, size_t block_index);
extern "C" char *fb2_rust_table_review(const char *xml, size_t block_index, size_t stage);
extern "C" char *fb2_rust_table_set_cell(const char *xml, size_t block_index, size_t row, size_t cell, const char *text);
extern "C" char *fb2_rust_table_action(const char *xml, size_t block_index, size_t row, size_t cell, const char *action);
extern "C" char *fb2_rust_metadata(const char *xml);
extern "C" char *fb2_rust_set_metadata(const char *xml, const char *title, const char *language, const char *annotation, const char *history);
extern "C" char *fb2_rust_set_metadata_field(const char *xml, const char *group, const char *tag, size_t index, const char *value);
extern "C" char *fb2_rust_format(const char *xml, size_t index, size_t start, size_t end, const char *tag);
extern "C" char *fb2_rust_set_link(const char *xml, size_t index, size_t start, size_t end, const char *href, bool note);
extern "C" char *fb2_rust_link_data(const char *xml, size_t index, size_t start, size_t end);
extern "C" char *fb2_rust_link_target(const char *xml, size_t index, size_t start, size_t end);
extern "C" char *fb2_rust_run_script(const char *xml, const char *path);
extern "C" char *fb2_rust_make_section(const char *xml, size_t index);
extern "C" char *fb2_rust_transform_block(const char *xml, size_t index, const char *command);
extern "C" char *fb2_rust_wrap_container(const char *xml, size_t first_index, size_t last_index, bool poem);
extern "C" char *fb2_rust_insert_epigraph(const char *xml, size_t index);
extern "C" char *fb2_rust_insert_annotation(const char *xml, size_t index);
extern "C" char *fb2_rust_insert_block(const char *xml, size_t index, const char *kind);
extern "C" char *fb2_rust_move_section(const char *xml, size_t block_index, bool inward);
extern "C" char *fb2_rust_merge_container(const char *xml, size_t block_index);
extern "C" char *fb2_rust_clone_container(const char *xml, size_t block_index);
extern "C" char *fb2_rust_insert_body(const char *xml);
extern "C" char *fb2_rust_insert_text_author(const char *xml, size_t block_index);
extern "C" char *fb2_rust_unwrap_section(const char *xml, size_t block_index);
extern "C" char *fb2_rust_split_container(const char *xml, size_t block_index);
extern "C" char *fb2_rust_delete_section(const char *xml, size_t block_index);
extern "C" char *fb2_rust_decode_xml(const unsigned char *data, size_t len);
extern "C" char *fb2_rust_encode_xml(const char *xml, const char *charset);
extern "C" char *fb2_rust_marker_count(const char *xml);
extern "C" char *fb2_rust_replace_markers(const char *xml, const char *replacement);
extern "C" char *fb2_rust_process_markers(const char *xml, const char *replacement, bool remove_empty_before);
extern "C" char *fb2_rust_update(const char *xml, const char *text);
extern "C" void fb2_rust_string_free(char *value);

class XmlHighlighter final : public QSyntaxHighlighter {
public:
    explicit XmlHighlighter(QTextDocument *document) : QSyntaxHighlighter(document) {
        tag_.setForeground(QColor(QStringLiteral("#315c91")));
        attribute_.setForeground(QColor(QStringLiteral("#7950a1")));
        value_.setForeground(QColor(QStringLiteral("#3d704d")));
        comment_.setForeground(QColor(QStringLiteral("#77808a")));
    }
protected:
    void highlightBlock(const QString &text) override {
        const QRegularExpression comments(QStringLiteral("<!--.*?-->"));
        auto comment = comments.globalMatch(text);
        while (comment.hasNext()) { const auto match = comment.next(); setFormat(match.capturedStart(), match.capturedLength(), comment_); }
        const QRegularExpression tags(QStringLiteral("</?[^>]+>"));
        auto tag = tags.globalMatch(text);
        while (tag.hasNext()) {
            const auto match = tag.next();
            setFormat(match.capturedStart(), match.capturedLength(), tag_);
            const QString fragment = match.captured();
            const QRegularExpression attributes(QStringLiteral("([A-Za-z_:][\\w:.-]*)(\\s*=\\s*)(\\\"[^\\\"]*\\\"|'[^']*')"));
            auto attribute = attributes.globalMatch(fragment);
            while (attribute.hasNext()) {
                const auto part = attribute.next();
                setFormat(match.capturedStart() + part.capturedStart(1), part.capturedLength(1), attribute_);
                setFormat(match.capturedStart() + part.capturedStart(3), part.capturedLength(3), value_);
            }
        }
    }
private:
    QTextCharFormat tag_;
    QTextCharFormat attribute_;
    QTextCharFormat value_;
    QTextCharFormat comment_;
};

class LinkTextEdit final : public QTextEdit {
public:
    using CtrlClickHandler = std::function<void(QTextCursor)>;
    using TableClickHandler = std::function<void(int, int, int)>;
    using QTextEdit::QTextEdit;
    void setCtrlClickHandler(CtrlClickHandler handler) { ctrl_click_handler_ = std::move(handler); }
    void setTableClickHandler(TableClickHandler handler) { table_click_handler_ = std::move(handler); }
    void setTypeLabelsEnabled(bool enabled) { type_labels_enabled_ = enabled; viewport()->update(); }
    void setFastMode(bool enabled) { fast_mode_ = enabled; viewport()->update(); }
    void setGuideStyle(const QColor &section, const QHash<QString, QColor> &containers, int width) {
        section_color_ = section;
        container_colors_ = containers;
        guide_width_ = qBound(1, width, 8);
        viewport()->update();
    }
    void setBlockInfo(const QJsonArray &info) {
        QHash<QString, QVector<int>> ranges;
        QHash<QString, ContainerSpan> container_ranges;
        for (int block_index = 0; block_index < info.size(); ++block_index) {
            const auto block_info = info.at(block_index).toObject();
            const QJsonArray path = block_info.value(QStringLiteral("sections")).toArray();
            for (int level = 0; level < path.size(); ++level) {
                const QString id = QString::number(static_cast<quint64>(path.at(level).toDouble()));
                auto it = ranges.find(id);
                if (it == ranges.end()) ranges.insert(id, {block_index, block_index, level, static_cast<int>(path.size())});
                else (*it)[1] = block_index;
            }
            const QJsonArray containers = block_info.value(QStringLiteral("containers")).toArray();
            for (int level = 0; level < containers.size(); ++level) {
                const auto container = containers.at(level).toObject();
                const QString kind = container.value(QStringLiteral("kind")).toString();
                const QString id = QString::number(static_cast<quint64>(container.value(QStringLiteral("id")).toDouble()));
                const QString key = kind + QLatin1Char(':') + id;
                auto it = container_ranges.find(key);
                if (it == container_ranges.end()) container_ranges.insert(key, {block_index, block_index, level, static_cast<int>(containers.size()), kind});
                else it->last_block = block_index;
            }
        }
        section_spans_.clear();
        section_spans_.reserve(ranges.size());
        for (auto it = ranges.cbegin(); it != ranges.cend(); ++it) {
            const QVector<int> span = it.value();
            if (span.size() >= 4) section_spans_.push_back({span[0], span[1], span[2], span[3]});
        }
        container_spans_.clear();
        container_spans_.reserve(container_ranges.size());
        for (auto it = container_ranges.cbegin(); it != container_ranges.cend(); ++it) container_spans_.push_back(it.value());
        table_spans_.clear();
        image_placeholders_.clear();
        type_labels_.clear();
        for (int block_index = 0; block_index < info.size(); ++block_index) {
            const auto block = info.at(block_index).toObject();
            const QString kind = block.value(QStringLiteral("kind")).toString();
            if (kind == QStringLiteral("Цитата") || kind == QStringLiteral("Эпиграф")
                || kind == QStringLiteral("Стих") || kind == QStringLiteral("Строфа")
                || kind == QStringLiteral("Таблица") || kind == QStringLiteral("Рисунок")
                || kind == QStringLiteral("Автор"))
                type_labels_.push_back({block_index, kind});
            if (kind == QStringLiteral("Рисунок") && block.value(QStringLiteral("images")).toArray().isEmpty())
                image_placeholders_.push_back(block_index);
            if (kind != QStringLiteral("Таблица")) continue;
            const auto table = block.value(QStringLiteral("tableData")).toObject();
            if (table.isEmpty()) continue;
            table_spans_.push_back({block_index, table.value(QStringLiteral("rows")).toInt(),
                table.value(QStringLiteral("columns")).toInt(), table.value(QStringLiteral("cells")).toArray()});
        }
        viewport()->update();
    }
protected:
    void paintEvent(QPaintEvent *event) override {
        QTextEdit::paintEvent(event);
        if (fast_mode_) return;
        if (section_spans_.isEmpty() && container_spans_.isEmpty() && table_spans_.isEmpty()
            && image_placeholders_.isEmpty() && (!type_labels_enabled_ || type_labels_.isEmpty())) return;
        QPainter painter(viewport());
        painter.setClipRect(event->rect());
        for (const SectionSpan &span : section_spans_) {
            const QTextBlock first_block = document()->findBlockByNumber(span.first_block);
            const QTextBlock last_block = document()->findBlockByNumber(span.last_block);
            if (!first_block.isValid() || !last_block.isValid()) continue;
            const QRect first_rect = cursorRect(QTextCursor(first_block));
            QTextCursor end_cursor(last_block);
            end_cursor.movePosition(QTextCursor::EndOfBlock);
            const QRect last_rect = cursorRect(end_cursor);
            const int x = first_rect.left() - (span.depth - span.level) * 18 + 1;
            painter.setPen(QPen(section_color_, guide_width_));
            painter.drawLine(x, first_rect.top(), x, last_rect.bottom());
        }
        for (const ContainerSpan &span : container_spans_) {
            const QTextBlock first_block = document()->findBlockByNumber(span.first_block);
            const QTextBlock last_block = document()->findBlockByNumber(span.last_block);
            if (!first_block.isValid() || !last_block.isValid()) continue;
            const QRect first_rect = cursorRect(QTextCursor(first_block));
            QTextCursor end_cursor(last_block);
            end_cursor.movePosition(QTextCursor::EndOfBlock);
            const QRect last_rect = cursorRect(end_cursor);
            const int x = first_rect.left() - (span.depth - span.level) * 12 - 2;
            painter.setPen(QPen(container_colors_.value(span.kind, QColor(Qt::gray)), guide_width_));
            painter.drawLine(x, first_rect.top(), x, last_rect.bottom());
        }
        for (const TableSpan &table : table_spans_) {
            if (table.rows <= 0 || table.columns <= 0) continue;
            const QTextBlock block = document()->findBlockByNumber(table.block);
            if (!block.isValid()) continue;
            const QRect anchor = cursorRect(QTextCursor(block));
            const int x = anchor.left();
            const int y = anchor.top();
            const int width = qMax(120, viewport()->width() - x - 18);
            const int row_height = 30;
            painter.save();
            painter.setFont(QFont(QStringLiteral("Verdana"), 10));
            for (const auto &cell_value : table.cells) {
                const auto cell = cell_value.toObject();
                const int row = cell.value(QStringLiteral("row")).toInt();
                const int column = cell.value(QStringLiteral("column")).toInt();
                const int row_span = qMax(1, cell.value(QStringLiteral("rowspan")).toInt(1));
                const int column_span = qMax(1, cell.value(QStringLiteral("colspan")).toInt(1));
                if (row < 0 || column < 0 || row >= table.rows || column >= table.columns) continue;
                const int left = x + width * column / table.columns;
                const int right = x + width * qMin(table.columns, column + column_span) / table.columns;
                const int top = y + row * row_height;
                const int bottom = y + qMin(table.rows, row + row_span) * row_height;
                const QRect rect(left, top, qMax(1, right - left), qMax(1, bottom - top));
                const bool heading = cell.value(QStringLiteral("heading")).toBool();
                painter.fillRect(rect, heading ? QColor(QStringLiteral("#75ffff")) : QColor(QStringLiteral("#bad5ed")));
                painter.setPen(QPen(QColor(QStringLiteral("#967814")), 1));
                painter.drawRect(rect);
                painter.setPen(heading ? QColor(QStringLiteral("#800080")) : QColor(QStringLiteral("#000080")));
                painter.drawText(rect.adjusted(5, 2, -5, -2), Qt::AlignVCenter | (heading ? Qt::AlignHCenter : Qt::AlignLeft),
                    cell.value(QStringLiteral("text")).toString());
            }
            painter.setPen(QPen(container_colors_.value(QStringLiteral("table"), QColor(QStringLiteral("#008080"))), guide_width_));
            painter.setBrush(Qt::NoBrush);
            painter.drawRect(QRect(x, y, width, row_height * table.rows));
            painter.restore();
        }
        for (const int block_index : image_placeholders_) {
            const QTextBlock block = document()->findBlockByNumber(block_index);
            if (!block.isValid()) continue;
            const QRect anchor = cursorRect(QTextCursor(block));
            const QRect placeholder(anchor.left(), anchor.top(), qMax(160, qMin(360, viewport()->width() - anchor.left() - 24)), 64);
            painter.setBrush(QColor(QStringLiteral("#eeeeee")));
            painter.setPen(QPen(QColor(QStringLiteral("#a0a0a0")), 1));
            painter.drawRect(placeholder);
            painter.setPen(QColor(QStringLiteral("#666666")));
            painter.drawText(placeholder, Qt::AlignCenter, QStringLiteral("Изображение не назначено"));
        }
        if (type_labels_enabled_) {
            painter.save();
            painter.setFont(QFont(QStringLiteral("Tahoma"), 7));
            for (const TypeLabel &label : type_labels_) {
                const QTextBlock block = document()->findBlockByNumber(label.block);
                if (!block.isValid()) continue;
                const QRect anchor = cursorRect(QTextCursor(block));
                const QRect text_rect(anchor.left() + 2, anchor.top() + 1, 90, 12);
                painter.setPen(QColor(QStringLiteral("#777777")));
                painter.drawText(text_rect, Qt::AlignLeft | Qt::AlignTop, label.kind);
            }
            painter.restore();
        }
    }
    void mousePressEvent(QMouseEvent *event) override {
        if (event->button() == Qt::LeftButton && (event->modifiers() & Qt::ControlModifier) && ctrl_click_handler_) {
            QTextCursor cursor = cursorForPosition(event->pos());
            cursor.select(QTextCursor::WordUnderCursor);
            if (cursor.hasSelection()) { ctrl_click_handler_(cursor); event->accept(); return; }
        }
        if (event->button() == Qt::LeftButton && table_click_handler_) {
            for (const TableSpan &table : table_spans_) {
                if (table.rows <= 0 || table.columns <= 0) continue;
                const QTextBlock block = document()->findBlockByNumber(table.block);
                if (!block.isValid()) continue;
                const QRect anchor = cursorRect(QTextCursor(block));
                const int x = anchor.left();
                const int y = anchor.top();
                const int width = qMax(120, viewport()->width() - x - 18);
                const QRect table_rect(x, y, width, 30 * table.rows);
                if (!table_rect.contains(event->pos())) continue;
                const int row = qBound(0, (event->pos().y() - y) / 30, table.rows - 1);
                const int column = qBound(0, (event->pos().x() - x) * table.columns / qMax(1, width), table.columns - 1);
                table_click_handler_(table.block, row, column);
                event->accept();
                return;
            }
        }
        QTextEdit::mousePressEvent(event);
    }
private:
    struct SectionSpan { int first_block; int last_block; int level; int depth; };
    struct ContainerSpan { int first_block; int last_block; int level; int depth; QString kind; };
    struct TableSpan { int block; int rows; int columns; QJsonArray cells; };
    struct TypeLabel { int block; QString kind; };
    CtrlClickHandler ctrl_click_handler_;
    TableClickHandler table_click_handler_;
    QVector<SectionSpan> section_spans_;
    QVector<ContainerSpan> container_spans_;
    QVector<TableSpan> table_spans_;
    QVector<int> image_placeholders_;
    QVector<TypeLabel> type_labels_;
    bool type_labels_enabled_ = true;
    bool fast_mode_ = false;
    QColor section_color_{QStringLiteral("#009600")};
    QHash<QString, QColor> container_colors_{{QStringLiteral("cite"), QColor(QStringLiteral("#b46400"))},
        {QStringLiteral("epigraph"), QColor(QStringLiteral("#0000f0"))},
        {QStringLiteral("poem"), QColor(QStringLiteral("#202020"))},
        {QStringLiteral("stanza"), QColor(QStringLiteral("#ff1493"))},
        {QStringLiteral("annotation"), QColor(QStringLiteral("#2c6b7b"))},
        {QStringLiteral("history"), QColor(QStringLiteral("#ff1515"))},
        {QStringLiteral("table"), QColor(QStringLiteral("#008080"))}};
    int guide_width_ = 2;
};

struct XmlTag {
    int start = 0;
    int end = 0;
    QString name;
    bool closing = false;
    bool self_closing = false;
};

struct ScriptRunState {
    QString source;
    QByteArray result;
    std::atomic_bool finished{false};
};

class MainWindow final : public QMainWindow {
public:
    MainWindow() {
        script_poll_timer_ = new QTimer(this);
        script_poll_timer_->setInterval(50);
        connect(script_poll_timer_, &QTimer::timeout, this, &MainWindow::pollScriptRun);
        tree_ = new QTreeWidget;
        tree_->setHeaderLabel(QStringLiteral("Секции"));
        tree_->setMinimumWidth(240);
        tree_->setFont(QFont(QStringLiteral("Tahoma"), 9));
        tree_->setIndentation(18);
        tree_->setUniformRowHeights(true);
        tree_->setAlternatingRowColors(false);
        tree_->setStyleSheet(QStringLiteral(
            "QTreeWidget { background: #ffffff; border: 1px solid #a0a0a0; }"
            "QHeaderView::section { background: #dcdcdc; border: 1px solid #b0b0b0;"
            " padding: 2px 4px; font: 8pt Tahoma; }"));
        tree_->setSelectionMode(QAbstractItemView::ExtendedSelection);
        connect(tree_, &QTreeWidget::itemExpanded, this, [this](QTreeWidgetItem *item) {
            item->setIcon(0, style()->standardIcon(QStyle::SP_DirOpenIcon));
        });
        connect(tree_, &QTreeWidget::itemCollapsed, this, [this](QTreeWidgetItem *item) {
            item->setIcon(0, style()->standardIcon(QStyle::SP_DirClosedIcon));
        });
        tree_->setContextMenuPolicy(Qt::CustomContextMenu);
        connect(tree_, &QWidget::customContextMenuRequested, this, [this](const QPoint &point) {
            QTreeWidgetItem *item = tree_->itemAt(point);
            if (!item) return;
            if (!item->isSelected()) {
                tree_->clearSelection();
                item->setSelected(true);
            }
            tree_->setCurrentItem(item);
            QMenu context(this);
            QAction *right = context.addAction(QStringLiteral("Сдвинуть вправо"));
            connect(right, &QAction::triggered, this, [this] { moveSection(true); });
            QAction *smart = context.addAction(QStringLiteral("Умно вложить вправо"));
            smart->setToolTip(QStringLiteral("Вложить выбранные секции в конец предыдущей секции"));
            connect(smart, &QAction::triggered, this, &MainWindow::moveSectionSmart);
            QAction *left = context.addAction(QStringLiteral("Сдвинуть влево"));
            connect(left, &QAction::triggered, this, [this] { moveSection(false); });
            context.addSeparator();
            QAction *merge = context.addAction(QStringLiteral("Склеить текущий блок с соседним"));
            connect(merge, &QAction::triggered, this, &MainWindow::mergeContainer);
            QAction *remove = context.addAction(QStringLiteral("Удалить секцию…"));
            connect(remove, &QAction::triggered, this, &MainWindow::deleteSection);
            context.exec(tree_->viewport()->mapToGlobal(point));
        });
        auto *link_editor = new LinkTextEdit;
        visual_editor_ = link_editor;
        editor_ = link_editor;
        editor_->setFont(QFont(QStringLiteral("Verdana"), 12));
        editor_->setAcceptRichText(false);
        link_editor->setCtrlClickHandler([this](QTextCursor cursor) { editor_->setTextCursor(cursor); gotoLinkTarget(); });
        link_editor->setTableClickHandler([this](int block, int row, int column) {
            table_block_ = block;
            refreshTableEditor();
            if (table_editor_) table_editor_->setCurrentCell(row, column);
            statusBar()->showMessage(QStringLiteral("Таблица · строка %1, столбец %2").arg(row + 1).arg(column + 1), 2500);
        });
        xml_editor_ = new QPlainTextEdit;
        xml_editor_->setLineWrapMode(QPlainTextEdit::NoWrap);
        xml_editor_->setFont(QFontDatabase::systemFont(QFontDatabase::FixedFont));
        new XmlHighlighter(xml_editor_->document());
        editor_stack_ = new QStackedWidget;
        editor_stack_->addWidget(editor_);
        editor_stack_->addWidget(xml_editor_);

        auto *description_panel = new QWidget;
        auto *description_layout = new QVBoxLayout(description_panel);
        description_layout->setContentsMargins(6, 4, 6, 4);
        description_layout->setSpacing(4);
        auto *identity_row = new QWidget(description_panel);
        auto *identity_layout = new QHBoxLayout(identity_row);
        identity_layout->setContentsMargins(0, 0, 0, 0);
        identity_layout->setSpacing(4);
        auto *title_label = new QLabel(QStringLiteral("Название:"), identity_row);
        auto *language_label = new QLabel(QStringLiteral("Язык:"), identity_row);
        title_editor_ = new QLineEdit(identity_row);
        language_editor_ = new QLineEdit(identity_row);
        title_editor_->setMinimumWidth(280);
        language_editor_->setMaximumWidth(110);
        identity_layout->addWidget(title_label);
        identity_layout->addWidget(title_editor_, 1);
        identity_layout->addWidget(language_label);
        identity_layout->addWidget(language_editor_);
        description_layout->addWidget(identity_row);
        auto *credits_row = new QWidget(description_panel);
        auto *credits_layout = new QHBoxLayout(credits_row);
        credits_layout->setContentsMargins(0, 0, 0, 0);
        credits_layout->setSpacing(4);
        auto *author_label = new QLabel(QStringLiteral("Автор:"), credits_row);
        auto *genre_label = new QLabel(QStringLiteral("Жанр:"), credits_row);
        authors_editor_ = new QLineEdit(credits_row);
        genres_editor_ = new QLineEdit(credits_row);
        authors_editor_->setReadOnly(true);
        genres_editor_->setReadOnly(true);
        authors_editor_->setToolTip(QStringLiteral("Редактируется через «Сервис → Данные книги…»"));
        genres_editor_->setToolTip(QStringLiteral("Редактируется через «Сервис → Данные книги…»"));
        credits_layout->addWidget(author_label);
        credits_layout->addWidget(authors_editor_, 1);
        credits_layout->addWidget(genre_label);
        credits_layout->addWidget(genres_editor_, 1);
        description_layout->addWidget(credits_row);
        auto make_description_field = [description_panel](const QString &title, QPlainTextEdit **editor) {
            auto *field = new QGroupBox(title, description_panel);
            auto *layout = new QVBoxLayout(field);
            layout->setContentsMargins(8, 6, 8, 6);
            layout->setSpacing(0);
            *editor = new QPlainTextEdit(field);
            (*editor)->setMinimumHeight(42);
            (*editor)->setFrameStyle(QFrame::StyledPanel | QFrame::Sunken);
            (*editor)->setHorizontalScrollBarPolicy(Qt::ScrollBarAlwaysOff);
            (*editor)->setVerticalScrollBarPolicy(Qt::ScrollBarAsNeeded);
            layout->addWidget(*editor);
            return field;
        };
        description_layout->addWidget(make_description_field(QStringLiteral("Аннотация"), &annotation_editor_));
        description_layout->addWidget(make_description_field(QStringLiteral("История"), &history_editor_));
        description_layout->setStretch(0, 1);
        description_layout->setStretch(1, 1);
        description_panel->setStyleSheet(QStringLiteral(
            "QWidget { background-color: #dcdcdc; }"
            "QGroupBox { background-color: #dcdcdc; border: 1px solid #c0c0c0;"
            " margin-top: 6px; padding-top: 4px; font: 8pt Tahoma; }"
            "QGroupBox::title { subcontrol-origin: margin; left: 8px; padding: 0 4px; color: #000000; }"
            "QLineEdit, QPlainTextEdit { background: #ffffff; border: 1px solid #7f9db8; font: 8pt Tahoma; }"));
        annotation_editor_->setFont(QFont(QStringLiteral("Tahoma"), 8));
        history_editor_->setFont(QFont(QStringLiteral("Tahoma"), 8));
        title_editor_->setFont(QFont(QStringLiteral("Tahoma"), 8));
        language_editor_->setFont(QFont(QStringLiteral("Tahoma"), 8));
        authors_editor_->setFont(QFont(QStringLiteral("Tahoma"), 8));
        genres_editor_->setFont(QFont(QStringLiteral("Tahoma"), 8));
        page_splitter_ = new QSplitter(Qt::Vertical);
        auto *page_splitter = page_splitter_;
        page_splitter->addWidget(description_panel);
        page_splitter->addWidget(editor_stack_);
        page_splitter->setStretchFactor(0, 0);
        page_splitter->setStretchFactor(1, 1);
        page_splitter->setCollapsible(0, true);
        page_splitter->setSizes({180, 580});

        auto *tree_panel = new QWidget;
        auto *tree_layout = new QVBoxLayout(tree_panel);
        tree_layout->setContentsMargins(0, 0, 0, 0);
        auto *tree_buttons = new QHBoxLayout;
        auto *outdent_button = new QToolButton(tree_panel);
        outdent_button->setText(QStringLiteral("←"));
        outdent_button->setToolTip(QStringLiteral("Переместить секцию влево, на уровень выше"));
        outdent_button->setAccessibleName(QStringLiteral("Переместить секцию влево"));
        auto *indent_button = new QToolButton(tree_panel);
        indent_button->setText(QStringLiteral("→"));
        indent_button->setToolTip(QStringLiteral("Переместить секцию внутрь предыдущей"));
        indent_button->setAccessibleName(QStringLiteral("Переместить секцию вправо"));
        auto *smart_button = new QToolButton(tree_panel);
        smart_button->setText(QStringLiteral("⇥"));
        smart_button->setToolTip(QStringLiteral("Умно вложить выбранные секции в конец предыдущей"));
        smart_button->setAccessibleName(QStringLiteral("Умно вложить секции вправо"));
        auto *merge_button = new QToolButton(tree_panel);
        merge_button->setText(QStringLiteral("↔"));
        merge_button->setToolTip(QStringLiteral("Склеить текущий блок с соседним блоком того же типа"));
        merge_button->setAccessibleName(QStringLiteral("Склеить блоки"));
        auto *delete_button = new QToolButton(tree_panel);
        delete_button->setText(QStringLiteral("×"));
        delete_button->setToolTip(QStringLiteral("Удалить секцию, содержащую текущий курсор"));
        delete_button->setAccessibleName(QStringLiteral("Удалить текущую секцию"));
        tree_buttons->addWidget(outdent_button);
        tree_buttons->addWidget(indent_button);
        tree_buttons->addWidget(smart_button);
        tree_buttons->addWidget(merge_button);
        tree_buttons->addWidget(delete_button);
        tree_buttons->addStretch(1);
        tree_layout->addLayout(tree_buttons);
        tree_layout->addWidget(tree_);
        connect(outdent_button, &QToolButton::clicked, this, [this] { moveSection(false); });
        connect(indent_button, &QToolButton::clicked, this, [this] { moveSection(true); });
        connect(smart_button, &QToolButton::clicked, this, &MainWindow::moveSectionSmart);
        connect(merge_button, &QToolButton::clicked, this, &MainWindow::mergeContainer);
        connect(delete_button, &QToolButton::clicked, this, &MainWindow::deleteSection);
        main_splitter_ = new QSplitter;
        auto *splitter = main_splitter_;
        splitter->addWidget(tree_panel);
        splitter->addWidget(page_splitter);
        splitter->setStretchFactor(1, 1);
        splitter->setSizes({250, 850});
        setCentralWidget(splitter);
        resize(1100, 760);
        setWindowTitle(QStringLiteral("FB2 Rust — Qt 6"));

        QMenu *menu = menuBar()->addMenu(QStringLiteral("Файл"));
        add(menu, QStringLiteral("Новая книга"), QKeySequence(), &MainWindow::newBook);
        add(menu, QStringLiteral("Открыть…"), QKeySequence::Open, &MainWindow::open);
        add(menu, QStringLiteral("Сохранить"), QKeySequence::Save, &MainWindow::save);
        add(menu, QStringLiteral("Сохранить как…"), QKeySequence::SaveAs, &MainWindow::saveAs);
        recent_menu_ = menu->addMenu(QStringLiteral("Недавние книги"));
        connect(recent_menu_, &QMenu::aboutToShow, this, [this] { rebuildRecentFilesMenu(); });
        add(menu, QStringLiteral("Найти…"), QKeySequence::Find, &MainWindow::findText);
        menu->addSeparator();
        QAction *quit = menu->addAction(QStringLiteral("Выход"));
        quit->setShortcut(QKeySequence::Quit);
        connect(quit, &QAction::triggered, this, [this] { close(); });
        QToolBar *file_bar = addToolBar(QStringLiteral("Команды"));
        file_bar->setObjectName(QStringLiteral("commandsToolbar"));
        file_bar->setMovable(false);
        file_bar->setIconSize(QSize(24, 24));
        file_bar->setToolButtonStyle(Qt::ToolButtonIconOnly);
        auto *new_button = file_bar->addAction(QStringLiteral("Создать"));
        new_button->setIcon(style()->standardIcon(QStyle::SP_FileIcon));
        new_button->setToolTip(QStringLiteral("Новая книга"));
        connect(new_button, &QAction::triggered, this, &MainWindow::newBook);
        auto *open_button = file_bar->addAction(QStringLiteral("Открыть"));
        open_button->setIcon(style()->standardIcon(QStyle::SP_DialogOpenButton));
        open_button->setToolTip(QStringLiteral("Открыть книгу"));
        connect(open_button, &QAction::triggered, this, &MainWindow::open);
        auto *save_button = file_bar->addAction(QStringLiteral("Сохранить"));
        save_button->setIcon(style()->standardIcon(QStyle::SP_DialogSaveButton));
        save_button->setToolTip(QStringLiteral("Сохранить книгу"));
        connect(save_button, &QAction::triggered, this, &MainWindow::save);
        file_bar->addSeparator();
        auto *validate_button = file_bar->addAction(QStringLiteral("Проверить"));
        validate_button->setIcon(style()->standardIcon(QStyle::SP_DialogApplyButton));
        validate_button->setToolTip(QStringLiteral("Проверить FB2"));
        connect(validate_button, &QAction::triggered, this, &MainWindow::validateBook);
        file_bar->addSeparator();
        auto *binary_button = file_bar->addAction(QStringLiteral("Вложение"));
        binary_button->setIcon(style()->standardIcon(QStyle::SP_DriveCDIcon));
        binary_button->setToolTip(QStringLiteral("Добавить бинарный объект"));
        connect(binary_button, &QAction::triggered, this, &MainWindow::addBinaryObject);
        auto *image_button = file_bar->addAction(QStringLiteral("Рисунок"));
        image_button->setIcon(style()->standardIcon(QStyle::SP_DesktopIcon));
        image_button->setToolTip(QStringLiteral("Вставить изображение"));
        connect(image_button, &QAction::triggered, this, &MainWindow::insertImageFile);
        file_bar->addSeparator();
        auto *design_button = file_bar->addAction(QStringLiteral("Дизайн"));
        design_button->setIcon(style()->standardIcon(QStyle::SP_FileDialogContentsView));
        design_button->setToolTip(QStringLiteral("Показать редактор книги"));
        connect(design_button, &QAction::triggered, this, [this] {
            if (source_mode_) toggleSourceMode();
            else editor_stack_->setCurrentWidget(editor_);
        });
        auto *source_button = file_bar->addAction(QStringLiteral("XML"));
        source_button->setIcon(style()->standardIcon(QStyle::SP_FileDialogDetailedView));
        source_button->setToolTip(QStringLiteral("Показать исходный XML"));
        connect(source_button, &QAction::triggered, this, [this] {
            if (!source_mode_) toggleSourceMode();
            else editor_stack_->setCurrentWidget(xml_editor_);
        });
        auto *description_button = file_bar->addAction(QStringLiteral("Описание"));
        description_button->setIcon(style()->standardIcon(QStyle::SP_DirOpenIcon));
        description_button->setToolTip(QStringLiteral("Показать или скрыть описание документа"));
        connect(description_button, &QAction::triggered, description_panel, [description_panel] {
            description_panel->setVisible(!description_panel->isVisible());
        });
        file_bar->addSeparator();
        auto *find_button = file_bar->addAction(QStringLiteral("Найти"));
        find_button->setIcon(style()->standardIcon(QStyle::SP_FileDialogContentsView));
        find_button->setToolTip(QStringLiteral("Найти текст"));
        connect(find_button, &QAction::triggered, this, &MainWindow::findText);
        QMenu *edit_menu = menuBar()->addMenu(QStringLiteral("Правка"));
        QAction *undo_action = edit_menu->addAction(QStringLiteral("Отменить"));
        undo_action->setShortcut(QKeySequence::Undo);
        connect(undo_action, &QAction::triggered, this, &MainWindow::undoText);
        QAction *redo_action = edit_menu->addAction(QStringLiteral("Повторить"));
        redo_action->setShortcut(QKeySequence::Redo);
        connect(redo_action, &QAction::triggered, this, &MainWindow::redoText);
        edit_menu->addSeparator();
        add(edit_menu, QStringLiteral("Вырезать"), QKeySequence::Cut, &MainWindow::cutText);
        add(edit_menu, QStringLiteral("Копировать"), QKeySequence::Copy, &MainWindow::copyText);
        add(edit_menu, QStringLiteral("Вставить"), QKeySequence::Paste, &MainWindow::pasteText);
        add(edit_menu, QStringLiteral("Выделить всё"), QKeySequence::SelectAll, &MainWindow::selectAllText);
        edit_menu->addSeparator();
        add(edit_menu, QStringLiteral("Найти…"), QKeySequence::Find, &MainWindow::findText);
        add(edit_menu, QStringLiteral("Найти далее"), QKeySequence(Qt::Key_F3), &MainWindow::findNext);
        add(edit_menu, QStringLiteral("Найти предыдущее"), QKeySequence(Qt::SHIFT | Qt::Key_F3), &MainWindow::findPrevious);
        add(edit_menu, QStringLiteral("Заменить…"), QKeySequence::Replace, &MainWindow::replaceText);
        add(edit_menu, QStringLiteral("Перейти к парному тегу"), QKeySequence(), &MainWindow::gotoMatchingTag);
        add(edit_menu, QStringLiteral("Перейти к ошибочному тегу"), QKeySequence(), &MainWindow::gotoWrongTag);
        add(edit_menu, QStringLiteral("Перейти к ссылке или сноске"), QKeySequence(Qt::CTRL | Qt::Key_Backspace), &MainWindow::gotoLinkTarget);
        add(edit_menu, QStringLiteral("Склеить со следующим блоком"), QKeySequence(Qt::ALT | Qt::Key_Delete), &MainWindow::mergeContainer);
        add(edit_menu, QStringLiteral("Клонировать секцию или блок"), QKeySequence(), &MainWindow::cloneContainer);
        add(edit_menu, QStringLiteral("Разделить контейнер перед текущим блоком"), QKeySequence(), &MainWindow::splitContainer);
        add(edit_menu, QStringLiteral("Удалить текущую секцию…"), QKeySequence(), &MainWindow::deleteSection);
        add(edit_menu, QStringLiteral("Убрать внешнюю секцию"), QKeySequence(), &MainWindow::unwrapSection);
        add(edit_menu, QStringLiteral("Умно вложить выбранные секции"), QKeySequence(), &MainWindow::moveSectionSmart);
        QMenu *view_menu = menuBar()->addMenu(QStringLiteral("Вид"));
        auto *tree_action = view_menu->addAction(QStringLiteral("Структура книги"));
        tree_action->setCheckable(true);
        tree_action->setChecked(true);
        connect(tree_action, &QAction::toggled, tree_panel, &QWidget::setVisible);
        auto *description_action = view_menu->addAction(QStringLiteral("Описание документа"));
        description_action->setCheckable(true);
        description_action->setChecked(true);
        connect(description_action, &QAction::toggled, description_panel, &QWidget::setVisible);
        auto *type_labels_action = view_menu->addAction(QStringLiteral("Метки типов блоков"));
        type_labels_action->setCheckable(true);
        type_labels_action->setChecked(true);
        connect(type_labels_action, &QAction::toggled, this, [this](bool enabled) {
            visual_editor_->setTypeLabelsEnabled(enabled);
            QSettings settings(QStringLiteral("FB2Rust"), QStringLiteral("FB2RustQt"));
            settings.setValue(QStringLiteral("showTypeLabels"), enabled);
        });
        auto *fast_mode_action = view_menu->addAction(QStringLiteral("Быстрый режим"));
        fast_mode_action->setCheckable(true);
        fast_mode_action->setToolTip(QStringLiteral("Скрыть структурные направляющие и графические подсказки"));
        connect(fast_mode_action, &QAction::toggled, this, [this](bool enabled) {
            visual_editor_->setFastMode(enabled);
            QSettings settings(QStringLiteral("FB2Rust"), QStringLiteral("FB2RustQt"));
            settings.setValue(QStringLiteral("fastMode"), enabled);
        });
        view_menu->addSeparator();
        QAction *source_action = view_menu->addAction(QStringLiteral("Переключить Дизайн / Код"));
        source_action->setShortcut(QKeySequence(Qt::Key_F6));
        connect(source_action, &QAction::triggered, this, [this] { toggleSourceMode(); });
        view_menu->addSeparator();
        QAction *commands_visibility = file_bar->toggleViewAction();
        commands_visibility->setText(QStringLiteral("Панель команд"));
        view_menu->addAction(commands_visibility);
        QToolBar *edit_bar = addToolBar(QStringLiteral("Правка"));
        edit_bar->setObjectName(QStringLiteral("editToolbar"));
        edit_bar->setMovable(false);
        edit_bar->setIconSize(QSize(24, 24));
        edit_bar->setToolButtonStyle(Qt::ToolButtonIconOnly);
        for (const auto &entry : QVector<QPair<QString, std::function<void()>>>{
                 {QStringLiteral("Отменить"), [this] { undoText(); }},
                 {QStringLiteral("Повторить"), [this] { redoText(); }},
                 {QStringLiteral("Вырезать"), [this] { cutText(); }},
                 {QStringLiteral("Копировать"), [this] { copyText(); }},
                 {QStringLiteral("Вставить"), [this] { pasteText(); }}}) {
            QAction *action = edit_bar->addAction(entry.first);
            if (entry.first == QStringLiteral("Отменить")) action->setIcon(style()->standardIcon(QStyle::SP_ArrowBack));
            else if (entry.first == QStringLiteral("Повторить")) action->setIcon(style()->standardIcon(QStyle::SP_ArrowForward));
            else if (entry.first == QStringLiteral("Вырезать")) action->setIcon(style()->standardIcon(QStyle::SP_TrashIcon));
            else if (entry.first == QStringLiteral("Копировать")) action->setIcon(style()->standardIcon(QStyle::SP_FileIcon));
            else if (entry.first == QStringLiteral("Вставить")) action->setIcon(style()->standardIcon(QStyle::SP_DialogOpenButton));
            action->setToolTip(entry.first);
            connect(action, &QAction::triggered, this, [run = entry.second] { run(); });
        }
        QAction *edit_visibility = edit_bar->toggleViewAction();
        edit_visibility->setText(QStringLiteral("Панель правки"));
        view_menu->addAction(edit_visibility);
        auto *status_visibility = view_menu->addAction(QStringLiteral("Строка состояния"));
        status_visibility->setCheckable(true);
        status_visibility->setChecked(true);
        connect(status_visibility, &QAction::toggled, this, [this](bool visible) { statusBar()->setVisible(visible); });
        view_menu->addSeparator();
        add(view_menu, QStringLiteral("Цвета и толщина линий…"), QKeySequence(), &MainWindow::editGuideStyle);
        connect(editor_, &QTextEdit::textChanged, this, [this] { dirty_ = true; });
        editor_->setContextMenuPolicy(Qt::CustomContextMenu);
        connect(editor_, &QWidget::customContextMenuRequested, this, [this](const QPoint &point) {
            auto *context = editor_->createStandardContextMenu();
            const QTextCursor selection = editor_->textCursor();
            if (selection.hasSelection()) {
                context->addSeparator();
                auto add_context = [this, context, selection](const QString &label, auto action) {
                    QAction *item = context->addAction(label);
                    connect(item, &QAction::triggered, this, [this, selection, action] {
                        editor_->setTextCursor(selection);
                        action();
                    });
                };
                add_context(QStringLiteral("Полужирный"), [this] { formatSelection("strong"); });
                add_context(QStringLiteral("Курсив"), [this] { formatSelection("emphasis"); });
                add_context(QStringLiteral("Ссылка…"), [this] { editLink(); });
                add_context(QStringLiteral("Сноска…"), [this] { editFootnote(); });
                add_context(QStringLiteral("Убрать ссылку"), [this] { removeLink(); });
                add_context(QStringLiteral("Снять форматирование"), [this] { formatSelection("clear"); });
            }
            context->exec(editor_->mapToGlobal(point));
            delete context;
        });
        connect(xml_editor_, &QPlainTextEdit::textChanged, this, [this] { if (!loading_source_) dirty_ = true; });
        connect(tree_, &QTreeWidget::currentItemChanged, this, [this](QTreeWidgetItem *item) {
            if (!item) return;
            const QTextBlock block = editor_->document()->findBlockByLineNumber(item->data(0, Qt::UserRole).toInt());
            if (!block.isValid()) return;
            editor_->setTextCursor(QTextCursor(block));
            editor_->ensureCursorVisible();
        });
        QMenu *insert_menu = menuBar()->addMenu(QStringLiteral("Вставка"));
        add(insert_menu, QStringLiteral("Добавить тело книги"), QKeySequence(), &MainWindow::insertBody);
        add(insert_menu, QStringLiteral("Создать секцию из абзаца"), QKeySequence(Qt::CTRL | Qt::Key_T), &MainWindow::makeSection);
        add(insert_menu, QStringLiteral("Новая секция из абзаца"), QKeySequence(Qt::SHIFT | Qt::Key_Return), &MainWindow::makeSection);
        insert_menu->addSeparator();
        add(insert_menu, QStringLiteral("Эпиграф"), QKeySequence(Qt::CTRL | Qt::Key_N), &MainWindow::makeEpigraph);
        add(insert_menu, QStringLiteral("Аннотация секции"), QKeySequence(Qt::CTRL | Qt::Key_J), &MainWindow::makeAnnotation);
        add(insert_menu, QStringLiteral("Стихи из абзаца"), QKeySequence(Qt::CTRL | Qt::Key_P), &MainWindow::makePoem);
        add(insert_menu, QStringLiteral("Цитата"), QKeySequence(Qt::ALT | Qt::Key_C), &MainWindow::makeQuote);
        add(insert_menu, QStringLiteral("Преобразовать абзац в эпиграф"), QKeySequence(), &MainWindow::convertEpigraph);
        add(insert_menu, QStringLiteral("Автор"), QKeySequence(Qt::ALT | Qt::Key_A), &MainWindow::makeAuthor);
        add(insert_menu, QStringLiteral("Добавить блок автора"), QKeySequence(), &MainWindow::addTextAuthor);
        add(insert_menu, QStringLiteral("Подзаголовок"), QKeySequence(Qt::ALT | Qt::Key_S), &MainWindow::makeSubtitle);
        add(insert_menu, QStringLiteral("Обычный абзац"), QKeySequence(Qt::ALT | Qt::Key_N), &MainWindow::makeParagraph);
        add(insert_menu, QStringLiteral("Абзац после текущего"), QKeySequence(), &MainWindow::insertParagraph);
        add(insert_menu, QStringLiteral("Пустая строка после текущего"), QKeySequence(), &MainWindow::insertEmptyLine);
        insert_menu->addSeparator();
        add(insert_menu, QStringLiteral("Вставить таблицу…"), QKeySequence(), &MainWindow::insertTable);
        add(insert_menu, QStringLiteral("Вставить изображение…"), QKeySequence(), &MainWindow::insertImageFile);
        add(insert_menu, QStringLiteral("Вставить изображение в абзац…"), QKeySequence(), &MainWindow::insertInlineImageFile);
        add(insert_menu, QStringLiteral("Добавить изображение секции…"), QKeySequence(), &MainWindow::addSectionImage);
        add(insert_menu, QStringLiteral("Добавить бинарный объект…"), QKeySequence(), &MainWindow::addBinaryObject);

        QToolBar *insert_bar = addToolBar(QStringLiteral("Вставка"));
        insert_bar->setObjectName(QStringLiteral("insertToolbar"));
        insert_bar->setMovable(false);
        insert_bar->setIconSize(QSize(24, 24));
        insert_bar->setToolButtonStyle(Qt::ToolButtonIconOnly);
        const QVector<QPair<QString, void (MainWindow::*)()>> insert_actions{
            {QStringLiteral("Абзац"), &MainWindow::insertParagraph},
            {QStringLiteral("Пустая строка"), &MainWindow::insertEmptyLine},
            {QStringLiteral("Секция"), &MainWindow::makeSection},
            {QStringLiteral("Таблица…"), &MainWindow::insertTable},
            {QStringLiteral("Рисунок…"), &MainWindow::insertImageFile}};
        for (const auto &entry : insert_actions) {
            QAction *action = insert_bar->addAction(entry.first);
            if (entry.first == QStringLiteral("Абзац")) action->setIcon(style()->standardIcon(QStyle::SP_FileIcon));
            else if (entry.first == QStringLiteral("Пустая строка")) action->setIcon(style()->standardIcon(QStyle::SP_FileDialogNewFolder));
            else if (entry.first == QStringLiteral("Секция")) action->setIcon(style()->standardIcon(QStyle::SP_DirIcon));
            else if (entry.first == QStringLiteral("Таблица…")) action->setIcon(style()->standardIcon(QStyle::SP_FileDialogDetailedView));
            else if (entry.first == QStringLiteral("Рисунок…")) action->setIcon(style()->standardIcon(QStyle::SP_DesktopIcon));
            action->setToolTip(entry.first);
            connect(action, &QAction::triggered, this, entry.second);
        }
        QAction *insert_visibility = insert_bar->toggleViewAction();
        insert_visibility->setText(QStringLiteral("Панель вставки"));
        view_menu->addAction(insert_visibility);

        QMenu *format_menu = menuBar()->addMenu(QStringLiteral("Стиль"));
        addFormatAction(format_menu, QStringLiteral("Полужирный"), QKeySequence::Bold, "strong");
        addFormatAction(format_menu, QStringLiteral("Курсив"), QKeySequence::Italic, "emphasis");
        addFormatAction(format_menu, QStringLiteral("Зачёркнутый"), QKeySequence(), "strikethrough");
        addFormatAction(format_menu, QStringLiteral("Верхний индекс"), QKeySequence(), "sup");
        addFormatAction(format_menu, QStringLiteral("Нижний индекс"), QKeySequence(), "sub");
        addFormatAction(format_menu, QStringLiteral("Подчёркнутый"), QKeySequence(), "underline");
        addFormatAction(format_menu, QStringLiteral("Код"), QKeySequence(), "code");
        format_menu->addSeparator();
        add(format_menu, QStringLiteral("Ссылка…"), QKeySequence(Qt::CTRL | Qt::Key_L), &MainWindow::editLink);
        add(format_menu, QStringLiteral("Сноска…"), QKeySequence(Qt::CTRL | Qt::Key_W), &MainWindow::editFootnote);
        add(format_menu, QStringLiteral("Убрать ссылку"), QKeySequence(), &MainWindow::removeLink);
        format_menu->addSeparator();
        addFormatAction(format_menu, QStringLiteral("Снять форматирование"), QKeySequence(), "clear");
        QToolBar *format_bar = addToolBar(QStringLiteral("Форматирование"));
        format_bar->setObjectName(QStringLiteral("formatToolbar"));
        format_bar->setMovable(false);
        format_bar->setIconSize(QSize(24, 24));
        addFormatAction(format_bar, QStringLiteral("Ж"), QKeySequence::Bold, "strong");
        addFormatAction(format_bar, QStringLiteral("К"), QKeySequence::Italic, "emphasis");
        addFormatAction(format_bar, QStringLiteral("Зачеркнуть"), QKeySequence(), "strikethrough");
        addFormatAction(format_bar, QStringLiteral("x²"), QKeySequence(), "sup");
        addFormatAction(format_bar, QStringLiteral("x₂"), QKeySequence(), "sub");
        format_bar->addSeparator();
        auto *normal_style = format_bar->addAction(QStringLiteral("Обычный"));
        normal_style->setToolTip(QStringLiteral("Обычный абзац"));
        connect(normal_style, &QAction::triggered, this, &MainWindow::makeParagraph);
        auto *subtitle_style = format_bar->addAction(QStringLiteral("Подзаголовок"));
        subtitle_style->setToolTip(QStringLiteral("Подзаголовок"));
        connect(subtitle_style, &QAction::triggered, this, &MainWindow::makeSubtitle);
        auto *author_style = format_bar->addAction(QStringLiteral("Автор"));
        author_style->setToolTip(QStringLiteral("Авторский блок"));
        connect(author_style, &QAction::triggered, this, &MainWindow::addTextAuthor);
        format_bar->addSeparator();
        auto *toolbar_link = format_bar->addAction(QStringLiteral("Ссылка"));
        toolbar_link->setToolTip(QStringLiteral("Добавить ссылку"));
        connect(toolbar_link, &QAction::triggered, this, &MainWindow::editLink);
        auto *toolbar_note = format_bar->addAction(QStringLiteral("Сноска"));
        toolbar_note->setToolTip(QStringLiteral("Добавить сноску"));
        connect(toolbar_note, &QAction::triggered, this, &MainWindow::editFootnote);
        auto *toolbar_remove_link = format_bar->addAction(QStringLiteral("Без ссылки"));
        toolbar_remove_link->setToolTip(QStringLiteral("Убрать ссылку"));
        connect(toolbar_remove_link, &QAction::triggered, this, &MainWindow::removeLink);
        auto *toolbar_spell = format_bar->addAction(QStringLiteral("Орфография"));
        toolbar_spell->setToolTip(QStringLiteral("Проверка орфографии"));
        connect(toolbar_spell, &QAction::triggered, this, &MainWindow::checkSpelling);
        QAction *format_visibility = format_bar->toggleViewAction();
        format_visibility->setText(QStringLiteral("Панель форматирования"));
        view_menu->addAction(format_visibility);

        QToolBar *links_bar = addToolBar(QStringLiteral("Ссылки"));
        links_bar->setObjectName(QStringLiteral("linksToolbar"));
        links_bar->setMovable(false);
        auto *add_link = links_bar->addAction(QStringLiteral("Ссылка…"));
        connect(add_link, &QAction::triggered, this, &MainWindow::editLink);
        auto *add_note = links_bar->addAction(QStringLiteral("Сноска…"));
        connect(add_note, &QAction::triggered, this, &MainWindow::editFootnote);
        links_bar->addSeparator();
        auto *follow_link = links_bar->addAction(QStringLiteral("Перейти к ссылке"));
        connect(follow_link, &QAction::triggered, this, &MainWindow::gotoLinkTarget);
        auto *remove_link = links_bar->addAction(QStringLiteral("Убрать ссылку"));
        connect(remove_link, &QAction::triggered, this, &MainWindow::removeLink);
        QAction *links_visibility = links_bar->toggleViewAction();
        links_visibility->setText(QStringLiteral("Панель ссылок"));
        view_menu->addAction(links_visibility);

        QToolBar *tables_bar = addToolBar(QStringLiteral("Таблицы"));
        tables_bar->setObjectName(QStringLiteral("tablesToolbar"));
        tables_bar->setMovable(false);
        auto *insert_table = tables_bar->addAction(QStringLiteral("Вставить таблицу…"));
        connect(insert_table, &QAction::triggered, this, &MainWindow::insertTable);
        tables_bar->addSeparator();
        for (const auto &entry : QVector<QPair<QString, QString>>{
                 {QStringLiteral("+ строка"), QStringLiteral("+ Строка")},
                 {QStringLiteral("− строка"), QStringLiteral("− Строка")},
                 {QStringLiteral("+ столбец"), QStringLiteral("+ Столбец")},
                 {QStringLiteral("− столбец"), QStringLiteral("− Столбец")}}) {
            QAction *action = tables_bar->addAction(entry.first);
            connect(action, &QAction::triggered, this, [this, command = entry.second] { tableAction(command); });
        }
        QAction *tables_visibility = tables_bar->toggleViewAction();
        tables_visibility->setText(QStringLiteral("Панель таблиц"));
        view_menu->addAction(tables_visibility);
        QMenu *service_menu = menuBar()->addMenu(QStringLiteral("Сервис"));
        add(service_menu, QStringLiteral("Данные книги…"), QKeySequence(), &MainWindow::editBookInfo);
        add(service_menu, QStringLiteral("Назначить рисунку вложение…"), QKeySequence(), &MainWindow::chooseImageAttachment);
        add(service_menu, QStringLiteral("Встроить изображение из файла…"), QKeySequence(), &MainWindow::embedImageFile);
        add(service_menu, QStringLiteral("Вложения и ссылки…"), QKeySequence(), &MainWindow::manageAttachments);
        add(service_menu, QStringLiteral("Работа с маркерами…"), QKeySequence(), &MainWindow::processMarkers);
        add(service_menu, QStringLiteral("Статистика текста…"), QKeySequence(), &MainWindow::showTextStats);
        add(service_menu, QStringLiteral("Проверка орфографии…"), QKeySequence(Qt::Key_F7), &MainWindow::checkSpelling);
        add(service_menu, QStringLiteral("Проверить FB2"), QKeySequence(Qt::Key_F8), &MainWindow::validateBook);
        add(service_menu, QStringLiteral("Папки скриптов…"), QKeySequence(), &MainWindow::manageScriptFolders);
        QSettings settings(QStringLiteral("FB2Rust"), QStringLiteral("FB2RustQt"));
        script_folders_ = settings.value(QStringLiteral("scriptFolders")).toStringList();
        recent_files_ = settings.value(QStringLiteral("recentFiles")).toStringList();
        find_history_ = settings.value(QStringLiteral("findHistory")).toStringList();
        replace_history_ = settings.value(QStringLiteral("replaceHistory")).toStringList();
        section_guide_color_ = settings.value(QStringLiteral("sectionGuideColor"), QColor(QStringLiteral("#009600"))).value<QColor>();
        guide_width_ = qBound(1, settings.value(QStringLiteral("guideWidth"), 2).toInt(), 8);
        const bool show_type_labels = settings.value(QStringLiteral("showTypeLabels"), true).toBool();
        type_labels_action->setChecked(show_type_labels);
        visual_editor_->setTypeLabelsEnabled(show_type_labels);
        const bool fast_mode = settings.value(QStringLiteral("fastMode"), false).toBool();
        fast_mode_action->setChecked(fast_mode);
        visual_editor_->setFastMode(fast_mode);
        for (auto it = container_guide_colors_.begin(); it != container_guide_colors_.end(); ++it) {
            const QString key = QStringLiteral("guideColor/") + it.key();
            it.value() = settings.value(key, it.value()).value<QColor>();
        }
        visual_editor_->setGuideStyle(section_guide_color_, container_guide_colors_, guide_width_);
        script_menu_ = menuBar()->addMenu(QStringLiteral("Скрипты"));
        connect(script_menu_, &QMenu::aboutToShow, this, [this] { rebuildScriptMenu(); });
        QToolBar *scripts_bar = addToolBar(QStringLiteral("Скрипты"));
        scripts_bar->setObjectName(QStringLiteral("scriptsToolbar"));
        scripts_bar->setMovable(false);
        auto *scripts_button = new QToolButton(scripts_bar);
        scripts_button->setText(QStringLiteral("Скрипты"));
        scripts_button->setPopupMode(QToolButton::InstantPopup);
        scripts_button->setMenu(script_menu_);
        scripts_bar->addWidget(scripts_button);
        QAction *scripts_visibility = scripts_bar->toggleViewAction();
        scripts_visibility->setText(QStringLiteral("Панель скриптов"));
        view_menu->addAction(scripts_visibility);
        QMenu *help_menu = menuBar()->addMenu(QStringLiteral("Справка"));
        add(help_menu, QStringLiteral("Клавиши редактора…"), QKeySequence(Qt::Key_F1), &MainWindow::showKeyboardHelp);
        add(help_menu, QStringLiteral("О программе…"), QKeySequence(), &MainWindow::showAbout);
        auto *dock = new QDockWidget(QStringLiteral("Свойства"), this);
        dock->setObjectName(QStringLiteral("propertiesDock"));
        auto *tabs = new QTabWidget(dock);
        block_info_ = new QLabel(QStringLiteral("Откройте книгу, чтобы увидеть свойства блока."), tabs);
        block_info_->setWordWrap(true);
        block_info_->setAlignment(Qt::AlignTop | Qt::AlignLeft);
        block_info_->setTextFormat(Qt::RichText);
        tabs->addTab(block_info_, QStringLiteral("Блок"));
        auto *book_info_page = new QWidget(tabs);
        auto *book_info_layout = new QVBoxLayout(book_info_page);
        auto *edit_book_info = new QPushButton(QStringLiteral("Редактировать данные книги…"), book_info_page);
        connect(edit_book_info, &QPushButton::clicked, this, &MainWindow::editBookInfo);
        book_info_layout->addWidget(edit_book_info, 0, Qt::AlignLeft);
        book_info_ = new QLabel(QStringLiteral("Откройте книгу, чтобы увидеть её данные."), book_info_page);
        auto *book_info = book_info_;
        book_info->setWordWrap(true);
        book_info->setAlignment(Qt::AlignTop | Qt::AlignLeft);
        book_info->setTextFormat(Qt::RichText);
        book_info_layout->addWidget(book_info);
        book_info_layout->addStretch(1);
        tabs->addTab(book_info_page, QStringLiteral("Книга"));
        connect(annotation_editor_, &QPlainTextEdit::textChanged, this, [this] { if (!loading_fields_) dirty_ = true; });
        connect(history_editor_, &QPlainTextEdit::textChanged, this, [this] { if (!loading_fields_) dirty_ = true; });
        connect(title_editor_, &QLineEdit::textChanged, this, [this] { if (!loading_fields_) dirty_ = true; });
        connect(language_editor_, &QLineEdit::textChanged, this, [this] { if (!loading_fields_) dirty_ = true; });
        property_tabs_ = tabs;
        table_page_ = new QWidget(tabs);
        auto *table_layout = new QVBoxLayout(table_page_);
        auto *table_actions = new QGridLayout;
        const QVector<QPair<QString, QString>> table_commands{
            {QStringLiteral("Строка ↑"), QStringLiteral("Строка выше")},
            {QStringLiteral("+ Строка"), QStringLiteral("+ Строка")},
            {QStringLiteral("− Строка"), QStringLiteral("− Строка")},
            {QStringLiteral("Столбец ←"), QStringLiteral("Столбец слева")},
            {QStringLiteral("+ Столбец"), QStringLiteral("+ Столбец")},
            {QStringLiteral("− Столбец"), QStringLiteral("− Столбец")},
            {QStringLiteral("Разделить"), QStringLiteral("Разделить")},
            {QStringLiteral("Объединить →"), QStringLiteral("Вправо")},
            {QStringLiteral("Объединить ↓"), QStringLiteral("Вниз")},
            {QStringLiteral("Шапка"), QStringLiteral("Шапка")},
            {QStringLiteral("Слева"), QStringLiteral("Слева")},
            {QStringLiteral("По центру"), QStringLiteral("По центру")},
            {QStringLiteral("Справа"), QStringLiteral("Справа")}};
        for (int i = 0; i < table_commands.size(); ++i) {
            const auto &label = table_commands[i].first;
            const auto &command = table_commands[i].second;
            auto *button = new QPushButton(label, table_page_);
            button->setMinimumHeight(28);
            table_actions->addWidget(button, i / 4, i % 4);
            connect(button, &QPushButton::clicked, this, [this, command] { tableAction(command); });
        }
        table_layout->addLayout(table_actions);
        table_editor_ = new QTableWidget(table_page_);
        table_editor_->setEditTriggers(QAbstractItemView::DoubleClicked | QAbstractItemView::EditKeyPressed | QAbstractItemView::AnyKeyPressed);
        table_editor_->horizontalHeader()->setSectionResizeMode(QHeaderView::Interactive);
        table_layout->addWidget(table_editor_);
        tabs->addTab(table_page_, QStringLiteral("Таблица"));
        connect(table_editor_, &QTableWidget::itemChanged, this, [this](QTableWidgetItem *item) { tableCellChanged(item); });
        connect(table_editor_, &QTableWidget::currentCellChanged, this, [this](int, int, int, int) {
            if (table_block_ < 0 || !editor_) return;
            const QTextBlock block = editor_->document()->findBlockByNumber(table_block_);
            if (!block.isValid()) return;
            editor_->setTextCursor(QTextCursor(block));
            editor_->ensureCursorVisible();
        });
        dock->setWidget(tabs);
        dock->setAllowedAreas(Qt::TopDockWidgetArea | Qt::RightDockWidgetArea);
        dock->setMaximumHeight(190);
        addDockWidget(Qt::TopDockWidgetArea, dock);
        if (settings.contains(QStringLiteral("windowGeometry"))) restoreGeometry(settings.value(QStringLiteral("windowGeometry")).toByteArray());
        if (settings.contains(QStringLiteral("windowState"))) restoreState(settings.value(QStringLiteral("windowState")).toByteArray());
        if (settings.contains(QStringLiteral("pageSplitter"))) page_splitter_->restoreState(settings.value(QStringLiteral("pageSplitter")).toByteArray());
        if (settings.contains(QStringLiteral("mainSplitter"))) main_splitter_->restoreState(settings.value(QStringLiteral("mainSplitter")).toByteArray());
        statusBar()->showMessage(QStringLiteral("Готово"));
        mode_indicator_ = new QLabel(QStringLiteral("Дизайн"), this);
        mode_indicator_->setMinimumWidth(72);
        mode_indicator_->setAlignment(Qt::AlignCenter);
        mode_indicator_->setStyleSheet(QStringLiteral("color: #555555; padding: 0 6px; border-left: 1px solid #b0b0b0;"));
        statusBar()->addPermanentWidget(mode_indicator_);
        connect(editor_, &QTextEdit::cursorPositionChanged, this, [this] {
            const auto cursor = editor_->textCursor();
            const auto info = cursor.blockNumber() < block_info_data_.size() ? block_info_data_.at(cursor.blockNumber()).toObject() : QJsonObject();
            statusBar()->showMessage(QStringLiteral("Блок %1 · позиция %2")
                .arg(cursor.blockNumber() + 1).arg(cursor.positionInBlock() + 1));
            updateBlockProperties(cursor, info);
            if (info.value("kind").toString() == QStringLiteral("Таблица")) {
                table_block_ = cursor.blockNumber();
                refreshTableEditor();
            } else {
                table_block_ = -1;
                if (property_tabs_->currentWidget() == table_page_) property_tabs_->setCurrentWidget(block_info_);
            }
            syncTreeToEditor();
        });
    }

protected:
    void closeEvent(QCloseEvent *event) override {
        if (!maybeSave()) { event->ignore(); return; }
        QSettings settings(QStringLiteral("FB2Rust"), QStringLiteral("FB2RustQt"));
        settings.setValue(QStringLiteral("windowGeometry"), saveGeometry());
        settings.setValue(QStringLiteral("windowState"), saveState());
        settings.setValue(QStringLiteral("pageSplitter"), page_splitter_->saveState());
        settings.setValue(QStringLiteral("mainSplitter"), main_splitter_->saveState());
        event->accept();
    }

private:
    void showKeyboardHelp() {
        QMessageBox::information(this, QStringLiteral("Клавиши редактора"),
            QStringLiteral("F2 — сохранить · Shift+F2 — сохранить как · F8 — проверить FB2\n"
                           "Ctrl+F — найти · Ctrl+H — заменить · F3 / Shift+F3 — следующее / предыдущее\n"
                           "Ctrl+B / Ctrl+I — полужирный / курсив · Ctrl+T — создать секцию\n"
                           "Shift+Enter — создать секцию из абзаца\n"
                           "F6 — переключить текстовый редактор и исходный XML\n"
                           "Ctrl+Z / Ctrl+Y — отменить / повторить · Ctrl+A — выделить всё"));
    }
    void showAbout() {
        QMessageBox::about(this, QStringLiteral("О программе"),
            QStringLiteral("<b>FB2 Rust — Qt 6</b><br>Редактор книг FictionBook 2.0.<br><br>"
                           "Миграционный прототип. Часть команд классического FictionBook Editor ещё переносится."));
    }

    void editGuideStyle() {
        QDialog dialog(this);
        dialog.setWindowTitle(QStringLiteral("Линии структуры книги"));
        auto *layout = new QVBoxLayout(&dialog);
        auto *form = new QFormLayout;
        layout->addLayout(form);
        QHash<QString, QColor> colors = container_guide_colors_;
        QColor section = section_guide_color_;
        auto add_color = [&dialog, form](const QString &label, QColor *color) {
            auto *button = new QPushButton(QString(), &dialog);
            auto update_label = [button, color, label] {
                button->setText(QStringLiteral("%1  %2").arg(label, color->name().toUpper()));
                button->setStyleSheet(QStringLiteral("text-align:left; padding:4px 8px; border-left:8px solid %1;").arg(color->name()));
            };
            update_label();
            QObject::connect(button, &QPushButton::clicked, &dialog, [color, update_label, label, &dialog] {
                const QColor selected = QColorDialog::getColor(*color, &dialog, label);
                if (!selected.isValid()) return;
                *color = selected;
                update_label();
            });
            form->addRow(label, button);
        };
        add_color(QStringLiteral("Секция"), &section);
        const QHash<QString, QString> labels{
            {QStringLiteral("cite"), QStringLiteral("Цитата")},
            {QStringLiteral("epigraph"), QStringLiteral("Эпиграф")},
            {QStringLiteral("poem"), QStringLiteral("Стихи")},
            {QStringLiteral("stanza"), QStringLiteral("Строфа")},
            {QStringLiteral("annotation"), QStringLiteral("Аннотация")},
            {QStringLiteral("history"), QStringLiteral("История")},
            {QStringLiteral("table"), QStringLiteral("Таблица")}};
        const QStringList color_order{QStringLiteral("cite"), QStringLiteral("epigraph"), QStringLiteral("poem"),
            QStringLiteral("stanza"), QStringLiteral("annotation"), QStringLiteral("history"), QStringLiteral("table")};
        for (const QString &key : color_order) add_color(labels.value(key), &colors[key]);
        auto *width = new QSpinBox(&dialog);
        width->setRange(1, 8);
        width->setSuffix(QStringLiteral(" px"));
        width->setValue(guide_width_);
        form->addRow(QStringLiteral("Толщина линий"), width);
        auto *buttons = new QDialogButtonBox(QDialogButtonBox::Save | QDialogButtonBox::Cancel, &dialog);
        for (auto *button : buttons->buttons()) button->setMinimumHeight(30);
        layout->addWidget(buttons);
        connect(buttons, &QDialogButtonBox::accepted, &dialog, &QDialog::accept);
        connect(buttons, &QDialogButtonBox::rejected, &dialog, &QDialog::reject);
        dialog.resize(420, 360);
        if (dialog.exec() != QDialog::Accepted) return;
        section_guide_color_ = section;
        container_guide_colors_ = colors;
        guide_width_ = width->value();
        visual_editor_->setGuideStyle(section_guide_color_, container_guide_colors_, guide_width_);
        QSettings settings(QStringLiteral("FB2Rust"), QStringLiteral("FB2RustQt"));
        settings.setValue(QStringLiteral("sectionGuideColor"), section_guide_color_);
        settings.setValue(QStringLiteral("guideWidth"), guide_width_);
        for (auto it = container_guide_colors_.cbegin(); it != container_guide_colors_.cend(); ++it)
            settings.setValue(QStringLiteral("guideColor/") + it.key(), it.value());
    }

    bool maybeSave() {
        if (!dirty_) return true;
        const auto choice = QMessageBox::question(this, QStringLiteral("Сохранение"), QStringLiteral("Сохранить изменения?"),
            QMessageBox::Save | QMessageBox::Discard | QMessageBox::Cancel);
        if (choice == QMessageBox::Discard) return true;
        if (choice == QMessageBox::Cancel) return false;
        save();
        return !dirty_;
    }

    void toggleSourceMode() {
        if (xml_.isEmpty()) { statusBar()->showMessage(QStringLiteral("Сначала откройте FB2-файл"), 3000); return; }
        if (!source_mode_) {
            const QByteArray source = xml_.toUtf8();
            const QByteArray text = editor_->toPlainText().toUtf8();
            char *updated = fb2_rust_update(source.constData(), text.constData());
            if (!updated) { QMessageBox::warning(this, QStringLiteral("Исходный XML"), QStringLiteral("Сначала исправьте неподдерживаемое изменение в редакторе.")); return; }
            xml_ = QString::fromUtf8(updated);
            fb2_rust_string_free(updated);
            loading_source_ = true;
            xml_editor_->setPlainText(xml_);
            loading_source_ = false;
            source_mode_ = true;
            editor_stack_->setCurrentWidget(xml_editor_);
            if (mode_indicator_) mode_indicator_->setText(QStringLiteral("XML"));
            statusBar()->showMessage(QStringLiteral("Режим исходного XML · F6 возвращает в редактор"), 4000);
            return;
        }
        const QString candidate = xml_editor_->toPlainText();
        const QByteArray bytes = candidate.toUtf8();
        char *rendered = fb2_rust_render(bytes.constData());
        if (!rendered) { QMessageBox::warning(this, QStringLiteral("Некорректный FB2"), QStringLiteral("XML не разобран. Исправьте ошибки перед возвратом в редактор.")); return; }
        const QString text = QString::fromUtf8(rendered);
        fb2_rust_string_free(rendered);
        xml_ = candidate;
        loading_source_ = true;
        editor_->setPlainText(text);
        loading_source_ = false;
        source_mode_ = false;
        editor_stack_->setCurrentWidget(editor_);
        if (mode_indicator_) mode_indicator_->setText(QStringLiteral("Дизайн"));
        rebuildTree();
        refreshBlockInfo();
        updateBookInfo();
        refreshDescriptionFields();
        statusBar()->showMessage(QStringLiteral("Возврат в режим редактора"), 3000);
    }
    void add(QMenu *menu, const QString &label, QKeySequence shortcut, void (MainWindow::*slot)()) {
        QAction *action = menu->addAction(label);
        action->setShortcut(shortcut);
        connect(action, &QAction::triggered, this, slot);
    }

    void undoText() { if (source_mode_) xml_editor_->undo(); else editor_->undo(); }
    void redoText() { if (source_mode_) xml_editor_->redo(); else editor_->redo(); }
    void cutText() { if (source_mode_) xml_editor_->cut(); else editor_->cut(); }
    void copyText() { if (source_mode_) xml_editor_->copy(); else editor_->copy(); }
    void pasteText() { if (source_mode_) xml_editor_->paste(); else editor_->paste(); }
    void selectAllText() { if (source_mode_) xml_editor_->selectAll(); else editor_->selectAll(); }

    void addFormatAction(QMenu *menu, const QString &label, QKeySequence shortcut, const char *tag) {
        QAction *action = menu->addAction(label);
        if (!shortcut.isEmpty()) action->setShortcut(shortcut);
        connect(action, &QAction::triggered, this, [this, tag] { formatSelection(tag); });
    }
    void addFormatAction(QToolBar *bar, const QString &label, QKeySequence shortcut, const char *tag) {
        QAction *action = bar->addAction(label);
        if (!shortcut.isEmpty()) action->setShortcut(shortcut);
        connect(action, &QAction::triggered, this, [this, tag] { formatSelection(tag); });
    }

    void formatSelection(const char *tag) {
        QTextCursor cursor = editor_->textCursor();
        if (!cursor.hasSelection() || cursor.blockNumber() != editor_->document()->findBlock(cursor.selectionEnd()).blockNumber()) {
            statusBar()->showMessage(QStringLiteral("Выделите фрагмент внутри одного абзаца"), 3500);
            return;
        }
        const QTextBlock block = cursor.block();
        const int start_chars = cursor.selectionStart() - block.position();
        const int end_chars = cursor.selectionEnd() - block.position();
        const auto text = block.text();
        const size_t start = static_cast<size_t>(text.left(start_chars).toUtf8().size());
        const size_t end = static_cast<size_t>(text.left(end_chars).toUtf8().size());
        const QByteArray source = xml_.toUtf8();
        char *formatted = fb2_rust_format(source.constData(), static_cast<size_t>(block.blockNumber()), start, end, tag);
        if (!formatted) { statusBar()->showMessage(QStringLiteral("Форматирование этого блока недоступно"), 3500); return; }
        xml_ = QString::fromUtf8(formatted);
        fb2_rust_string_free(formatted);
        const int cursor_position = cursor.position();
        const int anchor_position = cursor.anchor();
        const QByteArray updated = xml_.toUtf8();
        char *rendered = fb2_rust_render(updated.constData());
        if (rendered) {
            loading_source_ = true;
            editor_->setPlainText(QString::fromUtf8(rendered));
            loading_source_ = false;
            fb2_rust_string_free(rendered);
            refreshBlockInfo();
            QTextCursor restored(editor_->document());
            const int maximum = qMax(0, editor_->document()->characterCount() - 1);
            restored.setPosition(qBound(0, anchor_position, maximum));
            restored.setPosition(qBound(0, cursor_position, maximum), QTextCursor::KeepAnchor);
            editor_->setTextCursor(restored);
        }
        dirty_ = true;
        statusBar()->showMessage(QStringLiteral("Форматирование применено · не забудьте сохранить"), 3500);
    }

    void editLink() { showLinkDialog(false); }
    void editFootnote() { showLinkDialog(true); }

    void removeLink() {
        if (source_mode_ || xml_.isEmpty()) {
            statusBar()->showMessage(QStringLiteral("Переключитесь в режим редактора для работы со ссылками"), 3500);
            return;
        }
        QTextCursor cursor = editor_->textCursor();
        if (!cursor.hasSelection()) cursor.select(QTextCursor::WordUnderCursor);
        if (!cursor.hasSelection() || cursor.blockNumber() != editor_->document()->findBlock(cursor.selectionEnd()).blockNumber()) {
            statusBar()->showMessage(QStringLiteral("Выделите фрагмент ссылки внутри одного абзаца"), 3500);
            return;
        }
        const QTextBlock block = cursor.block();
        const int start_chars = cursor.selectionStart() - block.position();
        const int end_chars = cursor.selectionEnd() - block.position();
        const QString block_text = block.text();
        const size_t start = static_cast<size_t>(block_text.left(start_chars).toUtf8().size());
        const size_t end = static_cast<size_t>(block_text.left(end_chars).toUtf8().size());
        const QByteArray old_xml = xml_.toUtf8();
        const QByteArray current_text = editor_->toPlainText().toUtf8();
        char *synced = fb2_rust_update(old_xml.constData(), current_text.constData());
        if (!synced) { statusBar()->showMessage(QStringLiteral("Не удалось синхронизировать текст книги"), 3500); return; }
        char *existing = fb2_rust_link_data(synced, static_cast<size_t>(block.blockNumber()), start, end);
        if (!existing) {
            fb2_rust_string_free(synced);
            statusBar()->showMessage(QStringLiteral("На выделенном тексте нет ссылки"), 3000);
            return;
        }
        fb2_rust_string_free(existing);
        static const char empty_href[] = "";
        char *updated = fb2_rust_set_link(synced, static_cast<size_t>(block.blockNumber()), start, end, empty_href, false);
        fb2_rust_string_free(synced);
        if (!updated) { statusBar()->showMessage(QStringLiteral("Не удалось убрать ссылку"), 3000); return; }
        xml_ = QString::fromUtf8(updated);
        fb2_rust_string_free(updated);
        dirty_ = true;
        refreshBlockInfo();
        statusBar()->showMessage(QStringLiteral("Ссылка удалена · сохраните книгу"), 3500);
    }

    void gotoLinkTarget() {
        if (source_mode_) { statusBar()->showMessage(QStringLiteral("Переключитесь в режим редактора для перехода по ссылке"), 3500); return; }
        QTextCursor cursor = editor_->textCursor();
        if (!cursor.hasSelection()) cursor.select(QTextCursor::WordUnderCursor);
        if (!cursor.hasSelection()) { statusBar()->showMessage(QStringLiteral("Поставьте курсор на текст ссылки"), 3000); return; }
        if (cursor.blockNumber() != editor_->document()->findBlock(cursor.selectionEnd()).blockNumber()) {
            statusBar()->showMessage(QStringLiteral("Ссылка должна находиться внутри одного абзаца"), 3500); return;
        }
        const QTextBlock block = cursor.block();
        const QString block_text = block.text();
        const int start_chars = cursor.selectionStart() - block.position();
        const int end_chars = cursor.selectionEnd() - block.position();
        const size_t start = static_cast<size_t>(block_text.left(start_chars).toUtf8().size());
        const size_t end = static_cast<size_t>(block_text.left(end_chars).toUtf8().size());
        const QByteArray source = xml_.toUtf8();
        char *data = fb2_rust_link_data(source.constData(), static_cast<size_t>(block.blockNumber()), start, end);
        if (!data) { statusBar()->showMessage(QStringLiteral("На этом тексте нет ссылки"), 3000); return; }
        const auto link = QJsonDocument::fromJson(QByteArray(data)).object();
        fb2_rust_string_free(data);
        const QString href = link.value("href").toString();
        if (href.isEmpty()) { statusBar()->showMessage(QStringLiteral("На этом тексте нет ссылки"), 3000); return; }
        if (!href.startsWith(QLatin1Char('#'))) {
            if (!QDesktopServices::openUrl(QUrl(href))) statusBar()->showMessage(QStringLiteral("Не удалось открыть внешний адрес"), 3500);
            return;
        }
        char *raw = fb2_rust_link_target(source.constData(), static_cast<size_t>(block.blockNumber()), start, end);
        if (!raw) { statusBar()->showMessage(QStringLiteral("Внутренняя цель ссылки не найдена"), 3500); return; }
        bool ok = false;
        const int target = QString::fromUtf8(raw).toInt(&ok);
        fb2_rust_string_free(raw);
        if (!ok) { statusBar()->showMessage(QStringLiteral("Не удалось определить целевой абзац"), 3000); return; }
        const QTextBlock destination = editor_->document()->findBlockByLineNumber(target);
        if (!destination.isValid()) { statusBar()->showMessage(QStringLiteral("Целевой абзац не отображается в редакторе"), 3500); return; }
        editor_->setTextCursor(QTextCursor(destination));
        statusBar()->showMessage(QStringLiteral("Переход по ссылке выполнен"), 2500);
    }

    void showLinkDialog(bool is_note) {
        if (source_mode_) { statusBar()->showMessage(QStringLiteral("Переключитесь в режим редактора для работы со ссылками"), 3500); return; }
        QTextCursor cursor = editor_->textCursor();
        if (!cursor.hasSelection()) {
            cursor.select(QTextCursor::WordUnderCursor);
            if (!cursor.hasSelection()) { statusBar()->showMessage(QStringLiteral("Выделите текст ссылки"), 3000); return; }
        }
        if (cursor.blockNumber() != editor_->document()->findBlock(cursor.selectionEnd()).blockNumber()) {
            statusBar()->showMessage(QStringLiteral("Ссылка должна находиться внутри одного абзаца"), 3500); return;
        }
        const QTextBlock block = cursor.block();
        const int start_chars = cursor.selectionStart() - block.position();
        const int end_chars = cursor.selectionEnd() - block.position();
        const QString block_text = block.text();
        const size_t start = static_cast<size_t>(block_text.left(start_chars).toUtf8().size());
        const size_t end = static_cast<size_t>(block_text.left(end_chars).toUtf8().size());
        const QByteArray old_xml = xml_.toUtf8();
        const QByteArray current_text = editor_->toPlainText().toUtf8();
        char *synced = fb2_rust_update(old_xml.constData(), current_text.constData());
        if (!synced) { QMessageBox::warning(this, QStringLiteral("Ссылка"), QStringLiteral("Не удалось синхронизировать текущий текст с FB2.")); return; }
        const QString base_xml = QString::fromUtf8(synced);
        fb2_rust_string_free(synced);
        const QByteArray source = base_xml.toUtf8();
        char *link_raw = fb2_rust_link_data(source.constData(), static_cast<size_t>(block.blockNumber()), start, end);
        QJsonObject current_link;
        if (link_raw) { current_link = QJsonDocument::fromJson(QByteArray(link_raw)).object(); fb2_rust_string_free(link_raw); }
        QDialog dialog(this);
        dialog.setWindowTitle(QStringLiteral("Ссылка или сноска"));
        auto *layout = new QFormLayout(&dialog);
        auto *href = new QLineEdit(current_link.value("href").toString(), &dialog);
        href->setPlaceholderText(QStringLiteral("#id или https://…"));
        auto *note = new QCheckBox(QStringLiteral("Это сноска"), &dialog);
        note->setChecked(is_note || current_link.value("note").toBool());
        layout->addRow(QStringLiteral("Адрес:"), href);
        layout->addRow(QString(), note);
        auto *buttons = new QDialogButtonBox(QDialogButtonBox::Save | QDialogButtonBox::Cancel, &dialog);
        layout->addRow(buttons);
        connect(buttons, &QDialogButtonBox::accepted, &dialog, &QDialog::accept);
        connect(buttons, &QDialogButtonBox::rejected, &dialog, &QDialog::reject);
        if (dialog.exec() != QDialog::Accepted) return;
        const QByteArray target = href->text().toUtf8();
        char *updated = fb2_rust_set_link(source.constData(), static_cast<size_t>(block.blockNumber()), start, end,
            target.constData(), note->isChecked());
        if (!updated) { QMessageBox::warning(this, QStringLiteral("Ссылка"), QStringLiteral("Не удалось изменить ссылку в выбранном фрагменте.")); return; }
        xml_ = QString::fromUtf8(updated);
        fb2_rust_string_free(updated);
        dirty_ = true;
        refreshBlockInfo();
        statusBar()->showMessage(target.isEmpty() ? QStringLiteral("Ссылка удалена") : QStringLiteral("Ссылка добавлена · сохраните книгу"), 3500);
    }

    void makeSection() {
        const auto cursor = editor_->textCursor();
        const auto block = cursor.block();
        if (block.text().trimmed().isEmpty()) {
            statusBar()->showMessage(QStringLiteral("Поставьте курсор в непустой абзац"), 3000);
            return;
        }
        if (cursor.hasSelection() && (cursor.selectionStart() > block.position()
            || cursor.selectionEnd() < block.position() + block.length() - 1)) {
            statusBar()->showMessage(QStringLiteral("Для новой секции выделите весь абзац"), 3500);
            return;
        }
        const QByteArray source = xml_.toUtf8();
        char *updated = fb2_rust_make_section(source.constData(), static_cast<size_t>(block.blockNumber()));
        if (!updated) {
            statusBar()->showMessage(QStringLiteral("Этот блок нельзя преобразовать в секцию"), 3500);
            return;
        }
        xml_ = QString::fromUtf8(updated);
        fb2_rust_string_free(updated);
        dirty_ = true;
        rebuildTree();
        selectTreeBlock(block.blockNumber());
        refreshBlockInfo();
        statusBar()->showMessage(QStringLiteral("Создана новая секция · сохраните книгу"), 3500);
    }

    void mergeContainer() {
        if (source_mode_ || xml_.isEmpty()) { statusBar()->showMessage(QStringLiteral("Склейка доступна в режиме книги"), 3000); return; }
        const int index = editor_->textCursor().blockNumber();
        const QByteArray old_xml = xml_.toUtf8();
        const QByteArray text = editor_->toPlainText().toUtf8();
        char *synced = fb2_rust_update(old_xml.constData(), text.constData());
        if (!synced) { QMessageBox::warning(this, QStringLiteral("Склейка"), QStringLiteral("Сначала исправьте неподдерживаемое изменение в книге.")); return; }
        char *merged = fb2_rust_merge_container(synced, static_cast<size_t>(index));
        fb2_rust_string_free(synced);
        if (!merged) { statusBar()->showMessage(QStringLiteral("Следом нужен такой же блок без конфликтующей разметки или ID"), 4500); return; }
        xml_ = QString::fromUtf8(merged);
        fb2_rust_string_free(merged);
        const QByteArray updated = xml_.toUtf8();
        char *rendered = fb2_rust_render(updated.constData());
        if (!rendered) { QMessageBox::critical(this, QStringLiteral("Склейка"), QStringLiteral("Результат не удалось отобразить.")); return; }
        loading_source_ = true;
        editor_->setPlainText(QString::fromUtf8(rendered));
        loading_source_ = false;
        fb2_rust_string_free(rendered);
        const QTextBlock block = editor_->document()->findBlockByLineNumber(qBound(0, index, editor_->document()->blockCount() - 1));
        editor_->setTextCursor(QTextCursor(block));
        dirty_ = true;
        rebuildTree(); refreshBlockInfo(); updateBookInfo(); refreshDescriptionFields();
        statusBar()->showMessage(QStringLiteral("Соседние блоки склеены · сохраните книгу"), 4000);
    }

    void cloneContainer() {
        if (source_mode_ || xml_.isEmpty()) { statusBar()->showMessage(QStringLiteral("Клонирование доступно в режиме книги"), 3000); return; }
        const int index = editor_->textCursor().blockNumber();
        const QByteArray old_xml = xml_.toUtf8();
        const QByteArray text = editor_->toPlainText().toUtf8();
        char *synced = fb2_rust_update(old_xml.constData(), text.constData());
        if (!synced) { QMessageBox::warning(this, QStringLiteral("Клонирование"), QStringLiteral("Сначала исправьте неподдерживаемое изменение в книге.")); return; }
        char *updated = fb2_rust_clone_container(synced, static_cast<size_t>(index));
        fb2_rust_string_free(synced);
        if (!updated) { statusBar()->showMessage(QStringLiteral("На этой строке нет клонируемого блока"), 3500); return; }
        xml_ = QString::fromUtf8(updated);
        fb2_rust_string_free(updated);
        const QByteArray bytes = xml_.toUtf8();
        char *rendered = fb2_rust_render(bytes.constData());
        if (!rendered) { QMessageBox::critical(this, QStringLiteral("Клонирование"), QStringLiteral("Результат не удалось отобразить.")); return; }
        loading_source_ = true;
        editor_->setPlainText(QString::fromUtf8(rendered));
        loading_source_ = false;
        fb2_rust_string_free(rendered);
        const QTextBlock block = editor_->document()->findBlockByLineNumber(qBound(0, index, editor_->document()->blockCount() - 1));
        editor_->setTextCursor(QTextCursor(block));
        dirty_ = true;
        rebuildTree(); refreshBlockInfo(); updateBookInfo(); refreshDescriptionFields();
        statusBar()->showMessage(QStringLiteral("Пустая копия контейнера добавлена после исходного · сохраните книгу"), 4500);
    }

    void insertBody() {
        if (source_mode_ || xml_.isEmpty()) { statusBar()->showMessage(QStringLiteral("Добавление тела доступно в режиме книги"), 3000); return; }
        const QByteArray old_xml = xml_.toUtf8();
        const QByteArray text = editor_->toPlainText().toUtf8();
        char *synced = fb2_rust_update(old_xml.constData(), text.constData());
        if (!synced) { QMessageBox::warning(this, QStringLiteral("Добавить тело"), QStringLiteral("Сначала исправьте неподдерживаемое изменение в книге.")); return; }
        char *updated = fb2_rust_insert_body(synced);
        fb2_rust_string_free(synced);
        if (!updated) { QMessageBox::warning(this, QStringLiteral("Добавить тело"), QStringLiteral("Не удалось добавить тело книги.")); return; }
        xml_ = QString::fromUtf8(updated); fb2_rust_string_free(updated);
        const QByteArray bytes = xml_.toUtf8();
        char *rendered = fb2_rust_render(bytes.constData());
        if (!rendered) { QMessageBox::critical(this, QStringLiteral("Добавить тело"), QStringLiteral("Новое тело не удалось отобразить.")); return; }
        loading_source_ = true; editor_->setPlainText(QString::fromUtf8(rendered)); loading_source_ = false;
        fb2_rust_string_free(rendered);
        editor_->moveCursor(QTextCursor::End);
        dirty_ = true; rebuildTree(); refreshBlockInfo(); updateBookInfo(); refreshDescriptionFields();
        statusBar()->showMessage(QStringLiteral("Добавлено тело с заголовком и пустой секцией · сохраните книгу"), 4500);
    }

    void addTextAuthor() {
        if (source_mode_ || xml_.isEmpty()) { statusBar()->showMessage(QStringLiteral("Добавление автора доступно в режиме книги"), 3000); return; }
        const int index = editor_->textCursor().blockNumber();
        const QByteArray old_xml = xml_.toUtf8();
        const QByteArray text = editor_->toPlainText().toUtf8();
        char *synced = fb2_rust_update(old_xml.constData(), text.constData());
        if (!synced) { QMessageBox::warning(this, QStringLiteral("Добавить автора"), QStringLiteral("Сначала исправьте неподдерживаемое изменение в книге.")); return; }
        char *updated = fb2_rust_insert_text_author(synced, static_cast<size_t>(index));
        fb2_rust_string_free(synced);
        if (!updated) { statusBar()->showMessage(QStringLiteral("Поставьте курсор в цитату, эпиграф или стихотворение; пустой блок автора уже добавлен либо не поддерживается"), 4500); return; }
        xml_ = QString::fromUtf8(updated); fb2_rust_string_free(updated);
        const QByteArray bytes = xml_.toUtf8();
        char *rendered = fb2_rust_render(bytes.constData());
        if (!rendered) { QMessageBox::critical(this, QStringLiteral("Добавить автора"), QStringLiteral("Блок автора не удалось отобразить.")); return; }
        loading_source_ = true; editor_->setPlainText(QString::fromUtf8(rendered)); loading_source_ = false;
        fb2_rust_string_free(rendered);
        const QTextBlock block = editor_->document()->findBlockByLineNumber(qBound(0, index + 1, editor_->document()->blockCount() - 1));
        editor_->setTextCursor(QTextCursor(block));
        dirty_ = true; rebuildTree(); refreshBlockInfo(); updateBookInfo(); refreshDescriptionFields();
        statusBar()->showMessage(QStringLiteral("Добавлен пустой блок автора · сохраните книгу"), 4000);
    }

    void unwrapSection() {
        if (source_mode_ || xml_.isEmpty()) { statusBar()->showMessage(QStringLiteral("Снятие внешней секции доступно в режиме книги"), 3000); return; }
        const int index = editor_->textCursor().blockNumber();
        const QByteArray old_xml = xml_.toUtf8();
        const QByteArray text = editor_->toPlainText().toUtf8();
        char *synced = fb2_rust_update(old_xml.constData(), text.constData());
        if (!synced) { QMessageBox::warning(this, QStringLiteral("Внешняя секция"), QStringLiteral("Сначала исправьте неподдерживаемое изменение в книге.")); return; }
        char *updated = fb2_rust_unwrap_section(synced, static_cast<size_t>(index));
        fb2_rust_string_free(synced);
        if (!updated) { statusBar()->showMessage(QStringLiteral("Нельзя безопасно убрать уровень: проверьте вложенные секции, ID, язык и вводные блоки"), 4500); return; }
        xml_ = QString::fromUtf8(updated); fb2_rust_string_free(updated);
        const QByteArray bytes = xml_.toUtf8();
        char *rendered = fb2_rust_render(bytes.constData());
        if (!rendered) { QMessageBox::critical(this, QStringLiteral("Внешняя секция"), QStringLiteral("Результат не удалось отобразить.")); return; }
        loading_source_ = true; editor_->setPlainText(QString::fromUtf8(rendered)); loading_source_ = false;
        fb2_rust_string_free(rendered);
        const QTextBlock block = editor_->document()->findBlockByLineNumber(qBound(0, index, editor_->document()->blockCount() - 1));
        editor_->setTextCursor(QTextCursor(block));
        dirty_ = true; rebuildTree(); refreshBlockInfo(); updateBookInfo(); refreshDescriptionFields();
        statusBar()->showMessage(QStringLiteral("Внешний уровень секции снят · сохраните книгу"), 4500);
    }

    void splitContainer() {
        if (source_mode_ || xml_.isEmpty()) { statusBar()->showMessage(QStringLiteral("Разделение доступно в режиме книги"), 3000); return; }
        const int index = editor_->textCursor().blockNumber();
        const QByteArray old_xml = xml_.toUtf8();
        const QByteArray text = editor_->toPlainText().toUtf8();
        char *synced = fb2_rust_update(old_xml.constData(), text.constData());
        if (!synced) { QMessageBox::warning(this, QStringLiteral("Разделить контейнер"), QStringLiteral("Сначала исправьте неподдерживаемое изменение в книге.")); return; }
        char *updated = fb2_rust_split_container(synced, static_cast<size_t>(index));
        fb2_rust_string_free(synced);
        if (!updated) { statusBar()->showMessage(QStringLiteral("Операция доступна перед блоком с последующим содержимым секции, цитаты или эпиграфа; стихотворение делится по строфам"), 5000); return; }
        xml_ = QString::fromUtf8(updated); fb2_rust_string_free(updated);
        const QByteArray bytes = xml_.toUtf8();
        char *rendered = fb2_rust_render(bytes.constData());
        if (!rendered) { QMessageBox::critical(this, QStringLiteral("Разделить контейнер"), QStringLiteral("Результат не удалось отобразить.")); return; }
        loading_source_ = true; editor_->setPlainText(QString::fromUtf8(rendered)); loading_source_ = false;
        fb2_rust_string_free(rendered);
        const QTextBlock block = editor_->document()->findBlockByLineNumber(qBound(0, index, editor_->document()->blockCount() - 1));
        editor_->setTextCursor(QTextCursor(block));
        dirty_ = true; rebuildTree(); refreshBlockInfo(); updateBookInfo(); refreshDescriptionFields();
        statusBar()->showMessage(QStringLiteral("Контейнер разделён перед текущим блоком · сохраните книгу"), 4500);
    }

    void deleteSection() {
        if (source_mode_ || xml_.isEmpty()) { statusBar()->showMessage(QStringLiteral("Удаление секции доступно в режиме книги"), 3500); return; }
        if (QMessageBox::question(this, QStringLiteral("Удалить секцию"),
            QStringLiteral("Удалить текущую секцию вместе со всем её содержимым?"),
            QMessageBox::Yes | QMessageBox::Cancel, QMessageBox::Cancel) != QMessageBox::Yes) return;
        const int index = editor_->textCursor().blockNumber();
        const QByteArray old_xml = xml_.toUtf8();
        const QByteArray text = editor_->toPlainText().toUtf8();
        char *synced = fb2_rust_update(old_xml.constData(), text.constData());
        if (!synced) { QMessageBox::warning(this, QStringLiteral("Удалить секцию"), QStringLiteral("Сначала исправьте неподдерживаемое изменение в книге.")); return; }
        char *updated = fb2_rust_delete_section(synced, static_cast<size_t>(index));
        fb2_rust_string_free(synced);
        if (!updated) { QMessageBox::warning(this, QStringLiteral("Удалить секцию"), QStringLiteral("Секцию нельзя удалить: это оставит тело без разделов или удалит ID, на который ссылается другая часть книги.")); return; }
        xml_ = QString::fromUtf8(updated); fb2_rust_string_free(updated);
        const QByteArray bytes = xml_.toUtf8();
        char *rendered = fb2_rust_render(bytes.constData());
        if (!rendered) { QMessageBox::critical(this, QStringLiteral("Удалить секцию"), QStringLiteral("Результат не удалось отобразить.")); return; }
        loading_source_ = true; editor_->setPlainText(QString::fromUtf8(rendered)); loading_source_ = false;
        fb2_rust_string_free(rendered);
        const QTextBlock block = editor_->document()->findBlockByLineNumber(qBound(0, index, editor_->document()->blockCount() - 1));
        editor_->setTextCursor(QTextCursor(block));
        dirty_ = true; rebuildTree(); refreshBlockInfo(); updateBookInfo(); refreshDescriptionFields();
        statusBar()->showMessage(QStringLiteral("Секция удалена · сохраните книгу"), 4500);
    }

    void makeEpigraph() {
        if (source_mode_) { statusBar()->showMessage(QStringLiteral("Переключитесь в режим редактора для добавления эпиграфа"), 3500); return; }
        const int index = editor_->textCursor().blockNumber();
        const QByteArray old_xml = xml_.toUtf8();
        const QByteArray text = editor_->toPlainText().toUtf8();
        char *synced = fb2_rust_update(old_xml.constData(), text.constData());
        if (!synced) { QMessageBox::warning(this, QStringLiteral("Эпиграф"), QStringLiteral("Не удалось синхронизировать текущий текст с FB2.")); return; }
        char *updated = fb2_rust_insert_epigraph(synced, static_cast<size_t>(index));
        fb2_rust_string_free(synced);
        if (!updated) { statusBar()->showMessage(QStringLiteral("В этом месте нельзя добавить эпиграф"), 3500); return; }
        xml_ = QString::fromUtf8(updated);
        fb2_rust_string_free(updated);
        dirty_ = true;
        rebuildTree();
        refreshBlockInfo();
        statusBar()->showMessage(QStringLiteral("Эпиграф добавлен · сохраните книгу"), 3500);
    }
    void makeAnnotation() {
        if (source_mode_) { statusBar()->showMessage(QStringLiteral("Переключитесь в режим редактора для добавления аннотации"), 3500); return; }
        const int index = editor_->textCursor().blockNumber();
        const QByteArray old_xml = xml_.toUtf8();
        const QByteArray text = editor_->toPlainText().toUtf8();
        char *synced = fb2_rust_update(old_xml.constData(), text.constData());
        if (!synced) { QMessageBox::warning(this, QStringLiteral("Аннотация секции"), QStringLiteral("Не удалось синхронизировать текущий текст с FB2.")); return; }
        char *updated = fb2_rust_insert_annotation(synced, static_cast<size_t>(index));
        fb2_rust_string_free(synced);
        if (!updated) { statusBar()->showMessage(QStringLiteral("Аннотацию нельзя добавить в эту секцию либо она уже есть"), 3500); return; }
        xml_ = QString::fromUtf8(updated);
        fb2_rust_string_free(updated);
        dirty_ = true;
        rebuildTree();
        refreshBlockInfo();
        statusBar()->showMessage(QStringLiteral("Аннотация секции добавлена · сохраните книгу"), 3500);
    }
    void convertEpigraph() { transformCurrentBlock("Эпиграф"); }
    void makeQuote() {
        const QTextCursor selection = editor_->textCursor();
        if (!source_mode_ && selection.hasSelection()) {
            const int first = editor_->document()->findBlock(selection.selectionStart()).blockNumber();
            const int last = editor_->document()->findBlock(qMax(selection.selectionStart(), selection.selectionEnd() - 1)).blockNumber();
            if (last > first) { wrapSelectionInContainer(first, last, false); return; }
        }
        transformCurrentBlock("Цитата");
    }

    void wrapSelectionInContainer(int first, int last, bool poem) {
        if (source_mode_ || first < 0 || last < first) return;
        const QByteArray old_xml = xml_.toUtf8();
        const QByteArray text = editor_->toPlainText().toUtf8();
        char *synced = fb2_rust_update(old_xml.constData(), text.constData());
        const QString label = poem ? QStringLiteral("Стихи") : QStringLiteral("Цитата");
        if (!synced) { QMessageBox::warning(this, label, QStringLiteral("Не удалось синхронизировать выбранные абзацы.")); return; }
        char *updated = fb2_rust_wrap_container(synced, static_cast<size_t>(first), static_cast<size_t>(last), poem);
        fb2_rust_string_free(synced);
        if (!updated) { statusBar()->showMessage(poem ? QStringLiteral("Для стихов выберите соседние абзацы одной секции, аннотации, цитаты или эпиграфа") : QStringLiteral("Выберите соседние текстовые абзацы одной секции"), 3500); return; }
        xml_ = QString::fromUtf8(updated); fb2_rust_string_free(updated);
        const QByteArray bytes = xml_.toUtf8();
        char *rendered = fb2_rust_render(bytes.constData());
        if (!rendered) { QMessageBox::critical(this, label, QStringLiteral("Результат не удалось отобразить.")); return; }
        loading_source_ = true; editor_->setPlainText(QString::fromUtf8(rendered)); loading_source_ = false;
        fb2_rust_string_free(rendered);
        const QTextBlock block = editor_->document()->findBlockByLineNumber(qBound(0, first, editor_->document()->blockCount() - 1));
        editor_->setTextCursor(QTextCursor(block));
        dirty_ = true; rebuildTree(); refreshBlockInfo(); updateBookInfo(); refreshDescriptionFields();
        statusBar()->showMessage(poem ? QStringLiteral("Выделенные абзацы оформлены как стихотворение · сохраните книгу") : QStringLiteral("Выделенные абзацы объединены в цитату · сохраните книгу"), 4000);
    }
    void makeSubtitle() { transformCurrentBlock("Подзаголовок"); }
    void makeAuthor() { transformCurrentBlock("Автор"); }
    void makeParagraph() { transformCurrentBlock("Текст"); }
    void makePoem() {
        const QTextCursor selection = editor_->textCursor();
        if (!source_mode_ && selection.hasSelection()) {
            const int first = editor_->document()->findBlock(selection.selectionStart()).blockNumber();
            const int last = editor_->document()->findBlock(qMax(selection.selectionStart(), selection.selectionEnd() - 1)).blockNumber();
            if (last > first) { wrapSelectionInContainer(first, last, true); return; }
        }
        transformCurrentBlock("Стихи");
    }
    void insertParagraph() { insertBlock("p"); }
    void insertEmptyLine() { insertBlock("empty-line"); }
    void insertTable() {
        bool ok = false;
        const int rows = QInputDialog::getInt(this, QStringLiteral("Новая таблица"), QStringLiteral("Строки:"), 2, 1, 50, 1, &ok);
        if (!ok) return;
        const int columns = QInputDialog::getInt(this, QStringLiteral("Новая таблица"), QStringLiteral("Столбцы:"), 2, 1, 50, 1, &ok);
        if (!ok) return;
        const QByteArray kind = QStringLiteral("table:%1:%2").arg(rows).arg(columns).toUtf8();
        insertBlock(kind.constData());
    }

    void insertBlock(const char *kind) {
        if (source_mode_) { statusBar()->showMessage(QStringLiteral("Переключитесь в режим редактора для добавления блока"), 3500); return; }
        const int index = editor_->textCursor().blockNumber();
        const QByteArray old_xml = xml_.toUtf8();
        const QByteArray text = editor_->toPlainText().toUtf8();
        char *synced = fb2_rust_update(old_xml.constData(), text.constData());
        if (!synced) { QMessageBox::warning(this, QStringLiteral("Добавить блок"), QStringLiteral("Не удалось синхронизировать текущий текст с FB2.")); return; }
        char *updated = fb2_rust_insert_block(synced, static_cast<size_t>(index), kind);
        fb2_rust_string_free(synced);
        if (!updated) { statusBar()->showMessage(QStringLiteral("В этом месте нельзя добавить выбранный блок"), 3500); return; }
        xml_ = QString::fromUtf8(updated);
        fb2_rust_string_free(updated);
        const QByteArray bytes = xml_.toUtf8();
        char *rendered = fb2_rust_render(bytes.constData());
        if (rendered) {
            loading_source_ = true;
            editor_->setPlainText(QString::fromUtf8(rendered));
            loading_source_ = false;
            fb2_rust_string_free(rendered);
            const QTextBlock block = editor_->document()->findBlockByLineNumber(index + 1);
            if (block.isValid()) editor_->setTextCursor(QTextCursor(block));
        }
        dirty_ = true;
        rebuildTree();
        refreshBlockInfo();
        statusBar()->showMessage(QStringLiteral("Блок добавлен · сохраните книгу"), 3500);
    }

    void transformCurrentBlock(const char *command) {
        if (source_mode_) { statusBar()->showMessage(QStringLiteral("Переключитесь в режим редактора для изменения типа абзаца"), 3500); return; }
        const int index = editor_->textCursor().blockNumber();
        const QByteArray old_xml = xml_.toUtf8();
        const QByteArray current_text = editor_->toPlainText().toUtf8();
        char *synced = fb2_rust_update(old_xml.constData(), current_text.constData());
        if (!synced) { QMessageBox::warning(this, QStringLiteral("Тип абзаца"), QStringLiteral("Не удалось синхронизировать текущий текст с FB2.")); return; }
        const QByteArray cmd = QByteArray(command);
        char *updated = fb2_rust_transform_block(synced, static_cast<size_t>(index), cmd.constData());
        fb2_rust_string_free(synced);
        if (!updated) { statusBar()->showMessage(QStringLiteral("Этот блок нельзя преобразовать в выбранный тип"), 3500); return; }
        xml_ = QString::fromUtf8(updated);
        fb2_rust_string_free(updated);
        dirty_ = true;
        rebuildTree();
        refreshBlockInfo();
        statusBar()->showMessage(QStringLiteral("Тип абзаца изменён · сохраните книгу"), 3500);
    }

    void moveSectionSmart() {
        moveSection(true);
        if (!dirty_) return;
        statusBar()->showMessage(QStringLiteral("Smart Move: секции вложены в конец предыдущего раздела · сохраните книгу"), 4000);
    }

    void moveSection(bool inward) {
        if (dirty_) {
            statusBar()->showMessage(QStringLiteral("Сохраните изменения перед перемещением секции"), 3500);
            return;
        }
        auto selected = tree_->selectedItems();
        if (selected.isEmpty() && tree_->currentItem()) selected << tree_->currentItem();
        if (selected.isEmpty()) { statusBar()->showMessage(QStringLiteral("Выберите секции в дереве"), 3000); return; }
        QVector<int> blocks;
        QSet<int> section_ids;
        for (auto *item : selected) {
            blocks << item->data(0, Qt::UserRole).toInt();
            section_ids.insert(item->data(0, Qt::UserRole + 2).toInt());
        }
        std::sort(blocks.begin(), blocks.end());
        if (!inward) std::reverse(blocks.begin(), blocks.end());
        QString candidate = xml_;
        for (const int block : blocks) {
            const QByteArray source = candidate.toUtf8();
            char *updated = fb2_rust_move_section(source.constData(), static_cast<size_t>(block), inward);
            if (!updated) {
                statusBar()->showMessage(inward ? QStringLiteral("Не все выбранные секции можно вложить") : QStringLiteral("Не все выбранные секции можно поднять"), 3500);
                return;
            }
            candidate = QString::fromUtf8(updated);
            fb2_rust_string_free(updated);
        }
        xml_ = candidate;
        dirty_ = true;
        rebuildTree();
        for (QTreeWidgetItemIterator it(tree_); *it; ++it)
            if (section_ids.contains((*it)->data(0, Qt::UserRole + 2).toInt())) (*it)->setSelected(true);
        refreshBlockInfo();
        statusBar()->showMessage(QStringLiteral("Вложенность выбранных секций изменена · сохраните книгу"), 3500);
    }

    void open() {
        if (!maybeSave()) return;
        const QString path = QFileDialog::getOpenFileName(this, QStringLiteral("Открыть FB2"), QString(), QStringLiteral("FB2 (*.fb2);;Все файлы (*.*)"));
        if (path.isEmpty()) return;
        openPath(path);
    }
    void openRecent(const QString &path) {
        if (maybeSave()) openPath(path);
    }
    void openPath(const QString &path) {
        QFile file(path);
        if (!file.open(QIODevice::ReadOnly)) { QMessageBox::warning(this, QStringLiteral("Ошибка"), file.errorString()); return; }
        const QByteArray file_data = file.readAll();
        char *decoded = fb2_rust_decode_xml(reinterpret_cast<const unsigned char *>(file_data.constData()), static_cast<size_t>(file_data.size()));
        if (!decoded) { QMessageBox::warning(this, QStringLiteral("Ошибка кодировки"), QStringLiteral("Поддерживаются FB2 в UTF-8 и Windows-1251.")); return; }
        const auto decoded_info = QJsonDocument::fromJson(QByteArray(decoded)).object();
        fb2_rust_string_free(decoded);
        xml_ = decoded_info.value("xml").toString();
        charset_ = decoded_info.value("charset").toString(QStringLiteral("UTF-8"));
        char *rendered = fb2_rust_render(xml_.toUtf8().constData());
        if (!rendered) { QMessageBox::warning(this, QStringLiteral("Ошибка FB2"), QStringLiteral("Не удалось прочитать структуру книги")); return; }
        editor_->setPlainText(QString::fromUtf8(rendered));
        fb2_rust_string_free(rendered);
        source_mode_ = false;
        editor_stack_->setCurrentWidget(editor_);
        if (mode_indicator_) mode_indicator_->setText(QStringLiteral("Дизайн"));
        rebuildTree();
        refreshBlockInfo();
        updateBookInfo();
        refreshDescriptionFields();
        path_ = path;
        rememberRecentFile(path);
        dirty_ = false;
        setWindowTitle(QStringLiteral("FB2 Rust — Qt 6 — %1").arg(path));
    }

    void rebuildRecentFilesMenu() {
        recent_menu_->clear();
        if (recent_files_.isEmpty()) {
            QAction *empty = recent_menu_->addAction(QStringLiteral("Нет недавних книг"));
            empty->setEnabled(false);
            return;
        }
        for (const QString &path : recent_files_) {
            const QFileInfo info(path);
            QAction *item = recent_menu_->addAction(info.fileName().isEmpty() ? path : info.fileName());
            item->setToolTip(path);
            item->setEnabled(info.exists());
            connect(item, &QAction::triggered, this, [this, path] { openRecent(path); });
        }
    }
    void rememberRecentFile(const QString &path) {
        const QString absolute_path = QFileInfo(path).absoluteFilePath();
        recent_files_.removeAll(absolute_path);
        recent_files_.prepend(absolute_path);
        while (recent_files_.size() > 10) recent_files_.removeLast();
        QSettings settings(QStringLiteral("FB2Rust"), QStringLiteral("FB2RustQt"));
        settings.setValue(QStringLiteral("recentFiles"), recent_files_);
    }

    void newBook() {
        if (!maybeSave()) return;
        xml_ = QStringLiteral(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n"
            "<FictionBook xmlns=\"http://www.gribuser.ru/xml/fictionbook/2.0\" "
            "xmlns:xlink=\"http://www.w3.org/1999/xlink\">\n"
            "<description><title-info><genre>prose</genre><author><nickname/></author>"
            "<book-title>Без названия</book-title><lang>ru</lang></title-info>"
            "<document-info><author><nickname>FB2 Rust</nickname></author><date>%1</date>"
            "<id>%2</id><version>1.0</version></document-info></description>\n"
            "<body><section><title><p>Новая книга</p></title><p/></section></body>\n"
            "</FictionBook>")
            .arg(QDate::currentDate().toString(Qt::ISODate), QUuid::createUuid().toString(QUuid::WithoutBraces));
        charset_ = QStringLiteral("UTF-8");
        const QByteArray source = xml_.toUtf8();
        char *rendered = fb2_rust_render(source.constData());
        if (!rendered) { QMessageBox::warning(this, QStringLiteral("Новая книга"), QStringLiteral("Не удалось создать основу FB2.")); xml_.clear(); return; }
        editor_->setPlainText(QString::fromUtf8(rendered));
        fb2_rust_string_free(rendered);
        source_mode_ = false;
        editor_stack_->setCurrentWidget(editor_);
        if (mode_indicator_) mode_indicator_->setText(QStringLiteral("Дизайн"));
        path_.clear();
        rebuildTree();
        refreshBlockInfo();
        updateBookInfo();
        refreshDescriptionFields();
        dirty_ = true;
        setWindowTitle(QStringLiteral("FB2 Rust — Qt 6 — Новая книга"));
    }

    void save() { if (path_.isEmpty()) saveAs(); else write(path_); }
    void saveAs() {
        const QString path = QFileDialog::getSaveFileName(this, QStringLiteral("Сохранить FB2"), QString(), QStringLiteral("FB2 (*.fb2);;Все файлы (*.*)"));
        if (!path.isEmpty()) write(path);
    }
    void write(const QString &path) {
        QString base_xml = source_mode_ ? xml_editor_->toPlainText() : xml_;
        if (source_mode_) {
            const QByteArray candidate = base_xml.toUtf8();
            char *rendered = fb2_rust_render(candidate.constData());
            if (!rendered) { QMessageBox::warning(this, QStringLiteral("Ошибка сохранения"), QStringLiteral("Исходный XML содержит ошибку и не может быть сохранён как FB2.")); return; }
            fb2_rust_string_free(rendered);
        } else {
            const QByteArray source = base_xml.toUtf8();
            const QByteArray text = editor_->toPlainText().toUtf8();
            char *synced = fb2_rust_update(source.constData(), text.constData());
            if (!synced) { QMessageBox::warning(this, QStringLiteral("Ошибка сохранения"), QStringLiteral("Структура этого фрагмента FB2 не поддерживает такие изменения. Файл не изменён.")); return; }
            base_xml = QString::fromUtf8(synced);
            fb2_rust_string_free(synced);
        }
        const QByteArray xml_bytes = base_xml.toUtf8();
        const QString annotation_text = annotation_editor_->toPlainText();
        const QString history_text = history_editor_->toPlainText();
        const QString title_text = title_editor_->text();
        const QString language_text = language_editor_->text();
        const QByteArray annotation_bytes = annotation_text.toUtf8();
        const QByteArray history_bytes = history_text.toUtf8();
        const QByteArray title_bytes = title_text.toUtf8();
        const QByteArray language_bytes = language_text.toUtf8();
        const char *title_arg = title_text == original_title_ ? nullptr : title_bytes.constData();
        const char *language_arg = language_text == original_language_ ? nullptr : language_bytes.constData();
        const char *annotation_arg = annotation_text == original_annotation_ ? nullptr : annotation_bytes.constData();
        const char *history_arg = history_text == original_history_ ? nullptr : history_bytes.constData();
        char *with_metadata = fb2_rust_set_metadata(xml_bytes.constData(), title_arg, language_arg, annotation_arg, history_arg);
        if (!with_metadata) { QMessageBox::warning(this, QStringLiteral("Ошибка сохранения"), QStringLiteral("Не удалось обновить данные книги.")); return; }
        char *updated = with_metadata;
        if (!source_mode_) {
            const QByteArray text_bytes = editor_->toPlainText().toUtf8();
            updated = fb2_rust_update(with_metadata, text_bytes.constData());
            fb2_rust_string_free(with_metadata);
            if (!updated) { QMessageBox::warning(this, QStringLiteral("Ошибка сохранения"), QStringLiteral("Структура этого фрагмента FB2 не поддерживает такие изменения. Файл не изменён.")); return; }
        }
        const QString updated_xml = QString::fromUtf8(updated);
        const QByteArray updated_utf8 = updated_xml.toUtf8();
        QByteArray charset_bytes = charset_.toUtf8();
        char *encoded = fb2_rust_encode_xml(updated_utf8.constData(), charset_bytes.constData());
        if (!encoded && charset_.compare(QStringLiteral("UTF-8"), Qt::CaseInsensitive) != 0
            && QMessageBox::question(this, QStringLiteral("Кодировка"), QStringLiteral("В тексте есть символы вне %1. Перекодировать книгу в UTF-8?").arg(charset_), QMessageBox::Yes | QMessageBox::Cancel, QMessageBox::Cancel) == QMessageBox::Yes) {
            charset_ = QStringLiteral("UTF-8");
            charset_bytes = charset_.toUtf8();
            encoded = fb2_rust_encode_xml(updated_utf8.constData(), charset_bytes.constData());
        }
        if (!encoded) { fb2_rust_string_free(updated); QMessageBox::warning(this, QStringLiteral("Ошибка кодировки"), QStringLiteral("Не удалось записать книгу в %1.").arg(charset_)); return; }
        const auto encoded_info = QJsonDocument::fromJson(QByteArray(encoded)).object();
        fb2_rust_string_free(encoded);
        const QByteArray file_bytes = QByteArray::fromBase64(encoded_info.value("data").toString().toLatin1());
        const QString normalized_xml = encoded_info.value("xml").toString();
        QSaveFile file(path);
        if (!file.open(QIODevice::WriteOnly)) { fb2_rust_string_free(updated); QMessageBox::warning(this, QStringLiteral("Ошибка сохранения"), file.errorString()); return; }
        file.write(file_bytes);
        fb2_rust_string_free(updated);
        if (!file.commit()) QMessageBox::warning(this, QStringLiteral("Ошибка сохранения"), file.errorString());
        else {
            xml_ = normalized_xml;
            path_ = QFileInfo(path).absoluteFilePath();
            rememberRecentFile(path_);
            if (source_mode_) { loading_source_ = true; xml_editor_->setPlainText(xml_); loading_source_ = false; }
            dirty_ = false; rebuildTree(); refreshBlockInfo(); updateBookInfo(); refreshDescriptionFields();
        }
    }
    QTextDocument *searchDocument() const {
        return source_mode_ ? xml_editor_->document() : editor_->document();
    }
    QTextCursor searchCursor() const {
        return source_mode_ ? xml_editor_->textCursor() : editor_->textCursor();
    }
    void setSearchCursor(const QTextCursor &cursor) {
        if (source_mode_) { xml_editor_->setTextCursor(cursor); xml_editor_->setFocus(); }
        else { editor_->setTextCursor(cursor); editor_->setFocus(); }
    }
    void findText() {
        searchDialog(false);
    }
    void findNext() { findAgain(false); }
    void findPrevious() { findAgain(true); }
    QVector<XmlTag> xmlTags(const QString &source) const {
        QVector<XmlTag> tags;
        int i = 0;
        const auto is_name_start = [](QChar ch) { return ch.isLetter() || ch == QLatin1Char('_') || ch == QLatin1Char(':'); };
        const auto is_name_char = [](QChar ch) {
            return ch.isLetterOrNumber() || ch == QLatin1Char('_') || ch == QLatin1Char(':')
                || ch == QLatin1Char('-') || ch == QLatin1Char('.');
        };
        while (i < source.size()) {
            if (source.at(i) != QLatin1Char('<')) { ++i; continue; }
            if (source.mid(i, 4) == QStringLiteral("<!--")) {
                const int end = source.indexOf(QStringLiteral("-->"), i + 4);
                if (end < 0) break;
                i = end + 3;
                continue;
            }
            if (source.mid(i, 9) == QStringLiteral("<![CDATA[")) {
                const int end = source.indexOf(QStringLiteral("]]>") , i + 9);
                if (end < 0) break;
                i = end + 3;
                continue;
            }
            if (source.mid(i, 2) == QStringLiteral("<?")) {
                const int end = source.indexOf(QStringLiteral("?>"), i + 2);
                if (end < 0) break;
                i = end + 2;
                continue;
            }
            if (source.mid(i, 2) == QStringLiteral("<!")) {
                int bracket_depth = 0;
                QChar quote;
                int end = i + 2;
                for (; end < source.size(); ++end) {
                    const QChar ch = source.at(end);
                    if (!quote.isNull()) { if (ch == quote) quote = QChar(); continue; }
                    if (ch == QLatin1Char('\"') || ch == QLatin1Char('\'')) { quote = ch; continue; }
                    if (ch == QLatin1Char('[')) ++bracket_depth;
                    else if (ch == QLatin1Char(']')) bracket_depth = qMax(0, bracket_depth - 1);
                    else if (ch == QLatin1Char('>') && bracket_depth == 0) break;
                }
                if (end >= source.size()) break;
                i = end + 1;
                continue;
            }

            int cursor = i + 1;
            bool closing = false;
            if (cursor < source.size() && source.at(cursor) == QLatin1Char('/')) { closing = true; ++cursor; }
            if (cursor >= source.size() || !is_name_start(source.at(cursor))) { ++i; continue; }
            const int name_start = cursor++;
            while (cursor < source.size() && is_name_char(source.at(cursor))) ++cursor;
            const QString name = source.mid(name_start, cursor - name_start);
            QChar quote;
            int end = cursor;
            for (; end < source.size(); ++end) {
                const QChar ch = source.at(end);
                if (!quote.isNull()) { if (ch == quote) quote = QChar(); continue; }
                if (ch == QLatin1Char('\"') || ch == QLatin1Char('\'')) { quote = ch; continue; }
                if (ch == QLatin1Char('>')) break;
            }
            if (end >= source.size()) break;
            int last = end - 1;
            while (last >= cursor && source.at(last).isSpace()) --last;
            tags.append(XmlTag{i, end + 1, name, closing, !closing && last >= cursor && source.at(last) == QLatin1Char('/')});
            i = end + 1;
        }
        return tags;
    }
    void gotoMatchingTag() {
        if (!source_mode_) { statusBar()->showMessage(QStringLiteral("Переключитесь в исходный XML, чтобы перейти к тегу"), 3500); return; }
        const QString source = xml_editor_->toPlainText();
        const QVector<XmlTag> tags = xmlTags(source);
        const int position = xml_editor_->textCursor().position();
        int current = -1;
        for (int i = 0; i < tags.size(); ++i) if (position >= tags[i].start && position <= tags[i].end) { current = i; break; }
        if (current < 0) { statusBar()->showMessage(QStringLiteral("Поставьте курсор внутри открывающего или закрывающего тега"), 3500); return; }
        const XmlTag tag = tags[current];
        if (tag.self_closing) { statusBar()->showMessage(QStringLiteral("У этого тега нет пары"), 3000); return; }
        int depth = 0;
        int match = -1;
        if (!tag.closing) {
            for (int i = current + 1; i < tags.size(); ++i) {
                if (tags[i].name != tag.name) continue;
                if (tags[i].closing) { if (depth == 0) { match = i; break; } --depth; }
                else if (!tags[i].self_closing) ++depth;
            }
        } else {
            for (int i = current - 1; i >= 0; --i) {
                if (tags[i].name != tag.name) continue;
                if (!tags[i].closing && !tags[i].self_closing) { if (depth == 0) { match = i; break; } --depth; }
                else if (tags[i].closing) ++depth;
            }
        }
        if (match < 0) { statusBar()->showMessage(QStringLiteral("Парный тег не найден"), 3000); return; }
        QTextCursor cursor(xml_editor_->document());
        cursor.setPosition(tags[match].start);
        cursor.setPosition(tags[match].end, QTextCursor::KeepAnchor);
        xml_editor_->setTextCursor(cursor);
        xml_editor_->setFocus();
    }
    void gotoWrongTag() {
        if (!source_mode_) { statusBar()->showMessage(QStringLiteral("Переключитесь в исходный XML, чтобы проверить теги"), 3500); return; }
        const QVector<XmlTag> tags = xmlTags(xml_editor_->toPlainText());
        QVector<int> stack;
        QVector<int> wrong;
        for (int i = 0; i < tags.size(); ++i) {
            if (!tags[i].closing) { if (!tags[i].self_closing) stack.append(i); continue; }
            int matching_open = -1;
            for (int j = stack.size() - 1; j >= 0; --j) if (tags[stack[j]].name == tags[i].name) { matching_open = j; break; }
            if (matching_open < 0) { wrong.append(i); continue; }
            for (int j = stack.size() - 1; j > matching_open; --j) if (!wrong.contains(stack[j])) wrong.append(stack[j]);
            stack.resize(matching_open);
        }
        for (const int open : stack) if (!wrong.contains(open)) wrong.append(open);
        if (wrong.isEmpty()) { statusBar()->showMessage(QStringLiteral("Несовпадающих открывающих и закрывающих тегов не найдено"), 3500); return; }
        std::sort(wrong.begin(), wrong.end(), [&tags](int left, int right) { return tags[left].start < tags[right].start; });
        const int position = xml_editor_->textCursor().position();
        int target = wrong.front();
        for (const int candidate : wrong) if (tags[candidate].start > position) { target = candidate; break; }
        QTextCursor cursor(xml_editor_->document());
        cursor.setPosition(tags[target].start);
        cursor.setPosition(tags[target].end, QTextCursor::KeepAnchor);
        xml_editor_->setTextCursor(cursor);
        xml_editor_->setFocus();
        statusBar()->showMessage(QStringLiteral("Возможная ошибка в теге %1").arg(tags[target].name), 3500);
    }
    void replaceText() {
        searchDialog(true);
    }
    void findAgain(bool backward) {
        if (lastFind_.isEmpty()) { findText(); return; }
        QString error;
        const auto pattern = searchPattern(lastFind_, lastFindRegex_, lastFindCaseSensitive_, lastFindWholeWord_, &error);
        if (!pattern.isValid()) { statusBar()->showMessage(error, 4500); return; }
        QTextDocument::FindFlags flags;
        if (backward) flags |= QTextDocument::FindBackward;
        QTextDocument *document = searchDocument();
        QTextCursor found = document->find(pattern, searchCursor(), flags);
        if (found.isNull()) {
            QTextCursor edge(document);
            edge.movePosition(backward ? QTextCursor::End : QTextCursor::Start);
            found = document->find(pattern, edge, flags);
        }
        if (found.isNull()) { statusBar()->showMessage(QStringLiteral("Совпадение не найдено"), 3000); return; }
        setSearchCursor(found);
    }
    QRegularExpression searchPattern(const QString &query, bool regex, bool case_sensitive, bool whole_word, QString *error) const {
        if (query.isEmpty()) { *error = QStringLiteral("Введите текст для поиска"); return {}; }
        QString pattern = regex ? query : QRegularExpression::escape(query);
        if (whole_word) pattern = QStringLiteral("\\b(?:%1)\\b").arg(pattern);
        QRegularExpression::PatternOptions options = QRegularExpression::UseUnicodePropertiesOption;
        if (!case_sensitive) options |= QRegularExpression::CaseInsensitiveOption;
        QRegularExpression result(pattern, options);
        if (!result.isValid()) *error = result.errorString();
        return result;
    }
    QString expandReplacement(const QString &replacement, const QRegularExpressionMatch &match) const {
        QString output;
        for (int i = 0; i < replacement.size(); ++i) {
            const QChar ch = replacement.at(i);
            if ((ch == QLatin1Char('\\') || ch == QLatin1Char('$')) && i + 1 < replacement.size()) {
                const QChar next = replacement.at(i + 1);
                if (next.isDigit()) {
                    int end = i + 1;
                    while (end + 1 < replacement.size() && replacement.at(end + 1).isDigit()) ++end;
                    bool ok = false;
                    const int group = replacement.mid(i + 1, end - i).toInt(&ok);
                    if (ok) { output += match.captured(group); i = end; continue; }
                }
                if (ch == QLatin1Char('\\') && next == QLatin1Char('\\')) { output += QLatin1Char('\\'); ++i; continue; }
            }
            output += ch;
        }
        return output;
    }
    void rememberSearch(QStringList *history, const QString &value) {
        if (value.isEmpty()) return;
        history->removeAll(value);
        history->prepend(value);
        while (history->size() > 50) history->removeLast();
        QSettings settings(QStringLiteral("FB2Rust"), QStringLiteral("FB2RustQt"));
        settings.setValue(history == &find_history_ ? QStringLiteral("findHistory") : QStringLiteral("replaceHistory"), *history);
    }
    bool findMatch(QComboBox *needle, QCheckBox *regex, QCheckBox *case_sensitive, QCheckBox *whole_word, bool backward) {
        const QString query = needle->currentText();
        QString error;
        const auto pattern = searchPattern(query, regex->isChecked(), case_sensitive->isChecked(), whole_word->isChecked(), &error);
        if (!pattern.isValid()) { statusBar()->showMessage(error, 4500); return false; }
        rememberSearch(&find_history_, query);
        lastFind_ = query;
        lastFindRegex_ = regex->isChecked();
        lastFindCaseSensitive_ = case_sensitive->isChecked();
        lastFindWholeWord_ = whole_word->isChecked();
        QTextDocument::FindFlags flags;
        if (backward) flags |= QTextDocument::FindBackward;
        QTextDocument *document = searchDocument();
        QTextCursor found = document->find(pattern, searchCursor(), flags);
        if (found.isNull()) {
            QTextCursor edge(document);
            edge.movePosition(backward ? QTextCursor::End : QTextCursor::Start);
            found = document->find(pattern, edge, flags);
        }
        if (found.isNull()) { statusBar()->showMessage(QStringLiteral("Совпадение не найдено"), 3000); return false; }
        setSearchCursor(found);
        return true;
    }
    void searchDialog(bool with_replace) {
        QDialog dialog(this);
        dialog.setWindowTitle(with_replace ? QStringLiteral("Поиск и замена") : QStringLiteral("Найти"));
        auto *layout = new QVBoxLayout(&dialog);
        auto *form = new QFormLayout;
        const QTextCursor initial_cursor = searchCursor();
        const QString selected = initial_cursor.hasSelection() ? initial_cursor.selectedText() : lastFind_;
        auto *needle = new QComboBox(&dialog);
        needle->setEditable(true);
        needle->setInsertPolicy(QComboBox::NoInsert);
        needle->addItems(find_history_);
        needle->setEditText(selected);
        QComboBox *replacement = nullptr;
        if (with_replace) {
            replacement = new QComboBox(&dialog);
            replacement->setEditable(true);
            replacement->setInsertPolicy(QComboBox::NoInsert);
            replacement->addItems(replace_history_);
            form->addRow(QStringLiteral("Заменить на:"), replacement);
        }
        form->insertRow(0, QStringLiteral("Найти:"), needle);
        layout->addLayout(form);
        auto *options = new QHBoxLayout;
        auto *regex = new QCheckBox(QStringLiteral("Регулярное выражение"), &dialog);
        auto *case_sensitive = new QCheckBox(QStringLiteral("Учитывать регистр"), &dialog);
        auto *whole_word = new QCheckBox(QStringLiteral("Целое слово"), &dialog);
        options->addWidget(regex); options->addWidget(case_sensitive); options->addWidget(whole_word);
        layout->addLayout(options);
        auto *buttons = new QHBoxLayout;
        auto *next = new QPushButton(QStringLiteral("Найти далее"), &dialog);
        auto *previous = new QPushButton(QStringLiteral("Найти назад"), &dialog);
        QPushButton *replace = nullptr;
        QPushButton *all = nullptr;
        if (with_replace) { replace = new QPushButton(QStringLiteral("Заменить"), &dialog); all = new QPushButton(QStringLiteral("Заменить всё"), &dialog); }
        auto *close = new QPushButton(QStringLiteral("Закрыть"), &dialog);
        for (auto *button : {next, previous, replace, all, close}) if (button) button->setMinimumHeight(30);
        buttons->addWidget(next); buttons->addWidget(previous);
        if (replace) buttons->addWidget(replace);
        if (all) buttons->addWidget(all);
        buttons->addWidget(close);
        layout->addLayout(buttons);
        connect(next, &QPushButton::clicked, &dialog, [this, needle, regex, case_sensitive, whole_word] {
            findMatch(needle, regex, case_sensitive, whole_word, false);
        });
        connect(previous, &QPushButton::clicked, &dialog, [this, needle, regex, case_sensitive, whole_word] {
            findMatch(needle, regex, case_sensitive, whole_word, true);
        });
        if (replace) connect(replace, &QPushButton::clicked, &dialog, [this, needle, replacement, regex, case_sensitive, whole_word] {
            if (!searchCursor().hasSelection() && !findMatch(needle, regex, case_sensitive, whole_word, false)) return;
            QString error;
            const auto pattern = searchPattern(needle->currentText(), regex->isChecked(), case_sensitive->isChecked(), whole_word->isChecked(), &error);
            if (!pattern.isValid()) { statusBar()->showMessage(error, 4500); return; }
            const QString selected_text = searchCursor().selectedText();
            const auto match = pattern.match(selected_text);
            if (!match.hasMatch() || match.capturedStart() != 0 || match.capturedLength() != selected_text.size()) {
                findMatch(needle, regex, case_sensitive, whole_word, false); return;
            }
            rememberSearch(&find_history_, needle->currentText());
            rememberSearch(&replace_history_, replacement->currentText());
            QTextCursor cursor = searchCursor();
            cursor.insertText(expandReplacement(replacement->currentText(), match));
            setSearchCursor(cursor);
            findMatch(needle, regex, case_sensitive, whole_word, false);
        });
        if (all) connect(all, &QPushButton::clicked, &dialog, [this, needle, replacement, regex, case_sensitive, whole_word] {
            QString error;
            const auto pattern = searchPattern(needle->currentText(), regex->isChecked(), case_sensitive->isChecked(), whole_word->isChecked(), &error);
            if (!pattern.isValid()) { statusBar()->showMessage(error, 4500); return; }
            rememberSearch(&find_history_, needle->currentText());
            rememberSearch(&replace_history_, replacement->currentText());
            QTextDocument *document = searchDocument();
            QTextCursor cursor(document);
            cursor.movePosition(QTextCursor::Start);
            cursor.beginEditBlock();
            int count = 0;
            while (true) {
                QTextCursor found = document->find(pattern, cursor);
                if (found.isNull()) break;
                const auto match = pattern.match(found.selectedText());
                if (!match.hasMatch()) break;
                found.insertText(expandReplacement(replacement->currentText(), match));
                cursor = found;
                if (match.capturedLength() == 0) {
                    if (!cursor.movePosition(QTextCursor::NextCharacter)) break;
                }
                ++count;
            }
            cursor.endEditBlock();
            setSearchCursor(cursor);
            statusBar()->showMessage(QStringLiteral("Заменено: %1").arg(count), 4000);
        });
        connect(close, &QPushButton::clicked, &dialog, &QDialog::accept);
        dialog.resize(with_replace ? 760 : 620, 190);
        dialog.exec();
    }
    void updateBookInfo() {
        const QByteArray source = xml_.toUtf8();
        char *raw = fb2_rust_metadata(source.constData());
        if (!raw) { book_info_->setText(QStringLiteral("Нет данных книги.")); return; }
        const auto info = QJsonDocument::fromJson(QByteArray(raw)).object();
        fb2_rust_string_free(raw);
        const QStringList group_ids{QStringLiteral("title-info"), QStringLiteral("src-title-info"),
            QStringLiteral("document-info"), QStringLiteral("publish-info")};
        const QStringList headings{QStringLiteral("Книга"), QStringLiteral("Оригинал"),
            QStringLiteral("Документ"), QStringLiteral("Издание")};
        QString html = QStringLiteral("<div style='font-family:Tahoma; font-size:8pt; color:#303030'>");
        bool has_fields = false;
        for (int group_index = 0; group_index < group_ids.size(); ++group_index) {
            QStringList rows;
            for (const auto &entry : info.value(QStringLiteral("fields")).toArray()) {
                const auto field = entry.toObject();
                if (field.value(QStringLiteral("group")).toString() != group_ids[group_index]) continue;
                const QString label = field.value(QStringLiteral("label")).toString().toHtmlEscaped();
                const QString value = field.value(QStringLiteral("value")).toString().toHtmlEscaped();
                rows << QStringLiteral("<b>%1:</b> %2").arg(label, value.isEmpty() ? QStringLiteral("—") : value);
            }
            if (rows.isEmpty()) continue;
            has_fields = true;
            html += QStringLiteral("<p style='margin:5px 0 2px; color:#2c6b7b'><b>%1</b></p>").arg(headings[group_index]);
            html += rows.join(QStringLiteral("<br>"));
            html += QStringLiteral("<br>");
        }
        if (!has_fields) html += QStringLiteral("Нет данных книги.");
        html += QStringLiteral("</div>");
        book_info_->setText(html);
    }
    void updateBlockProperties(const QTextCursor &cursor, const QJsonObject &info) {
        const QString kind = info.value(QStringLiteral("kind")).toString(QStringLiteral("Текст"));
        QString html = QStringLiteral("<div style='font-family:Tahoma; font-size:8pt; color:#303030'>");
        html += QStringLiteral("<p style='margin:0 0 5px; color:#2c6b7b'><b>%1</b></p>").arg(kind.toHtmlEscaped());
        html += QStringLiteral("<b>Уровень:</b> %1<br><b>Символов:</b> %2")
            .arg(info.value(QStringLiteral("depth")).toInt()).arg(cursor.block().text().size());
        if (kind == QStringLiteral("Таблица")) {
            const auto table = info.value(QStringLiteral("tableData")).toObject();
            html += QStringLiteral("<br><b>Размер:</b> %1 × %2")
                .arg(table.value(QStringLiteral("rows")).toInt()).arg(table.value(QStringLiteral("columns")).toInt());
        } else if (!info.value(QStringLiteral("images")).toArray().isEmpty()) {
            QStringList refs;
            for (const auto &ref : info.value(QStringLiteral("images")).toArray()) refs << ref.toString().toHtmlEscaped();
            html += QStringLiteral("<br><b>Изображения:</b> %1").arg(refs.join(QStringLiteral(", ")));
        }
        const QString preview = cursor.block().text().left(300).toHtmlEscaped();
        if (!preview.isEmpty() && kind != QStringLiteral("Таблица"))
            html += QStringLiteral("<p style='margin:6px 0 0'>%1</p>").arg(preview);
        html += QStringLiteral("</div>");
        block_info_->setText(html);
    }
    void refreshDescriptionFields() {
        const QByteArray source = xml_.toUtf8();
        char *raw = fb2_rust_metadata(source.constData());
        if (!raw) return;
        const auto info = QJsonDocument::fromJson(QByteArray(raw)).object();
        fb2_rust_string_free(raw);
        loading_fields_ = true;
        original_title_ = info.value("title").toString();
        original_language_ = info.value("language").toString();
        original_annotation_ = info.value("annotation").toString();
        original_history_ = info.value("history").toString();
        title_editor_->setText(original_title_);
        language_editor_->setText(original_language_);
        QStringList authors;
        for (const auto &author : info.value("authors").toArray()) authors << author.toString();
        QStringList genres;
        for (const auto &genre : info.value("genres").toArray()) genres << genre.toString();
        authors_editor_->setText(authors.join(QStringLiteral(", ")));
        genres_editor_->setText(genres.join(QStringLiteral(", ")));
        annotation_editor_->setPlainText(original_annotation_);
        history_editor_->setPlainText(original_history_);
        loading_fields_ = false;
    }
    void editBookInfo() {
        if (xml_.isEmpty()) { statusBar()->showMessage(QStringLiteral("Сначала откройте FB2-файл"), 3000); return; }
        const QByteArray source = xml_.toUtf8();
        char *raw = fb2_rust_metadata(source.constData());
        if (!raw) return;
        const auto info = QJsonDocument::fromJson(QByteArray(raw)).object();
        fb2_rust_string_free(raw);
        QDialog dialog(this);
        dialog.setWindowTitle(QStringLiteral("Данные книги"));
        auto *layout = new QVBoxLayout(&dialog);
        auto *tabs = new QTabWidget(&dialog);
        const QStringList groups{QStringLiteral("title-info"), QStringLiteral("src-title-info"), QStringLiteral("document-info"), QStringLiteral("publish-info")};
        const QStringList titles{QStringLiteral("Книга"), QStringLiteral("Оригинал"), QStringLiteral("Документ"), QStringLiteral("Издание")};
        QHash<QString, QFormLayout *> forms;
        for (int i = 0; i < groups.size(); ++i) {
            auto *scroll = new QScrollArea(tabs);
            scroll->setWidgetResizable(true);
            auto *page = new QWidget(scroll);
            auto *form = new QFormLayout(page);
            form->setFieldGrowthPolicy(QFormLayout::AllNonFixedFieldsGrow);
            scroll->setWidget(page);
            tabs->addTab(scroll, titles[i]);
            forms.insert(groups[i], form);
        }
        QVector<QPair<QJsonObject, QLineEdit *>> edits;
        for (const auto &entry : info.value("fields").toArray()) {
            const auto field = entry.toObject();
            const QString group = field.value("group").toString();
            auto *form = forms.value(group, nullptr);
            if (!form) continue;
            auto *editor = new QLineEdit(field.value("value").toString(), &dialog);
            form->addRow(field.value("label").toString(), editor);
            edits.append(qMakePair(field, editor));
        }
        layout->addWidget(tabs);
        auto *buttons = new QDialogButtonBox(QDialogButtonBox::Save | QDialogButtonBox::Cancel, &dialog);
        for (auto *button : buttons->buttons()) button->setMinimumHeight(30);
        layout->addWidget(buttons);
        connect(buttons, &QDialogButtonBox::accepted, &dialog, &QDialog::accept);
        connect(buttons, &QDialogButtonBox::rejected, &dialog, &QDialog::reject);
        dialog.resize(760, 620);
        if (dialog.exec() != QDialog::Accepted) return;
        QString candidate = xml_;
        for (const auto &edit : edits) {
            const auto field = edit.first;
            const QString value = edit.second->text();
            if (value == field.value("value").toString()) continue;
            const QByteArray current_xml = candidate.toUtf8();
            const QByteArray group = field.value("group").toString().toUtf8();
            const QByteArray tag = field.value("tag").toString().toUtf8();
            const QByteArray value_utf8 = value.toUtf8();
            char *updated = fb2_rust_set_metadata_field(current_xml.constData(), group.constData(), tag.constData(),
                static_cast<size_t>(field.value("index").toInt()), value_utf8.constData());
            if (!updated) { QMessageBox::warning(this, QStringLiteral("Данные книги"), QStringLiteral("Не удалось изменить поле «%1». Остальные изменения не применены.").arg(field.value("label").toString())); return; }
            candidate = QString::fromUtf8(updated);
            fb2_rust_string_free(updated);
        }
        if (candidate == xml_) return;
        xml_ = candidate;
        dirty_ = true;
        updateBookInfo();
    }
    void validateBook() {
        if (xml_.isEmpty()) { statusBar()->showMessage(QStringLiteral("Сначала откройте FB2-файл"), 3000); return; }
        QString source = source_mode_ ? xml_editor_->toPlainText() : xml_;
        if (!source_mode_) {
            const QByteArray old_xml = source.toUtf8();
            const QByteArray text = editor_->toPlainText().toUtf8();
            char *synced = fb2_rust_update(old_xml.constData(), text.constData());
            if (!synced) { QMessageBox::warning(this, QStringLiteral("Проверка FB2"), QStringLiteral("Сначала исправьте неподдерживаемое изменение в редакторе.")); return; }
            source = QString::fromUtf8(synced);
            fb2_rust_string_free(synced);
        }
        const QByteArray bytes = source.toUtf8();
        char *raw = fb2_rust_validate(bytes.constData());
        if (!raw) { QMessageBox::warning(this, QStringLiteral("Проверка FB2"), QStringLiteral("Не удалось запустить проверку.")); return; }
        const auto result = QJsonDocument::fromJson(QByteArray(raw)).object();
        fb2_rust_string_free(raw);
        const QString details = result.value("message").toString();
        if (result.value("valid").toBool()) {
            if (details.isEmpty()) QMessageBox::information(this, QStringLiteral("Проверка FB2"), QStringLiteral("Ошибок не найдено. Структура соответствует схеме FB2."));
            else showValidationDetails(QStringLiteral("Структура соответствует схеме FB2. Найдены предупреждения:"), details);
        } else {
            showValidationDetails(QStringLiteral("Документ не прошёл проверку схемы FB2."), details);
        }
    }
    void showValidationDetails(const QString &heading, const QString &details) {
        QDialog dialog(this);
        dialog.setWindowTitle(QStringLiteral("Проверка FB2"));
        auto *layout = new QVBoxLayout(&dialog);
        auto *label = new QLabel(heading, &dialog);
        label->setWordWrap(true);
        layout->addWidget(label);
        auto *issues = new QListWidget(&dialog);
        const QRegularExpression location(QStringLiteral("^(\\d+):(\\d+)\\s+(.*)$"));
        for (const QString &line : details.split(QLatin1Char('\n'), Qt::SkipEmptyParts)) {
            auto *item = new QListWidgetItem(line, issues);
            const auto match = location.match(line);
            if (match.hasMatch()) {
                item->setData(Qt::UserRole, match.captured(1).toInt());
                item->setData(Qt::UserRole + 1, match.captured(2).toInt());
            }
        }
        layout->addWidget(issues);
        auto *buttons = new QDialogButtonBox(QDialogButtonBox::Close, &dialog);
        auto *go = buttons->addButton(QStringLiteral("Перейти к месту"), QDialogButtonBox::ActionRole);
        auto navigate = [this, &dialog, issues] {
            const auto *item = issues->currentItem();
            if (!item || item->data(Qt::UserRole).toInt() < 1) return;
            if (!source_mode_) toggleSourceMode();
            const int line = item->data(Qt::UserRole).toInt() - 1;
            const int column = item->data(Qt::UserRole + 1).toInt() - 1;
            const QTextBlock block = xml_editor_->document()->findBlockByNumber(line);
            if (!block.isValid()) return;
            QTextCursor cursor(xml_editor_->document());
            cursor.setPosition(qMin(block.position() + qMax(0, column), block.position() + block.length() - 1));
            xml_editor_->setTextCursor(cursor);
            xml_editor_->setFocus();
            dialog.accept();
        };
        connect(go, &QPushButton::clicked, &dialog, navigate);
        connect(issues, &QListWidget::itemDoubleClicked, &dialog, [navigate](QListWidgetItem *) { navigate(); });
        connect(buttons, &QDialogButtonBox::rejected, &dialog, &QDialog::accept);
        layout->addWidget(buttons);
        dialog.resize(780, 360);
        dialog.exec();
    }
    void showTextStats() {
        if (xml_.isEmpty()) { statusBar()->showMessage(QStringLiteral("Сначала откройте книгу"), 3000); return; }
        QString source;
        if (source_mode_) source = xml_editor_->toPlainText();
        else {
            const QByteArray old_xml = xml_.toUtf8();
            const QByteArray text = editor_->toPlainText().toUtf8();
            char *synced = fb2_rust_update(old_xml.constData(), text.constData());
            if (!synced) { QMessageBox::warning(this, QStringLiteral("Статистика текста"), QStringLiteral("Не удалось синхронизировать текущий текст с FB2.")); return; }
            source = QString::fromUtf8(synced);
            fb2_rust_string_free(synced);
        }
        const QByteArray bytes = source.toUtf8();
        char *raw = fb2_rust_document_stats(bytes.constData());
        if (!raw) { QMessageBox::warning(this, QStringLiteral("Статистика текста"), QStringLiteral("Не удалось посчитать статистику этой книги.")); return; }
        const auto stats = QJsonDocument::fromJson(QByteArray(raw)).object();
        fb2_rust_string_free(raw);
        QMessageBox::information(this, QStringLiteral("Статистика текста"),
            QStringLiteral("Слова: %1\nЗнаки с пробелами: %2\nЗнаки без пробелов: %3\n\nАбзацы: %4\nСекции: %5\nТаблицы: %6\nРисунки: %7")
                .arg(stats.value("words").toInt())
                .arg(stats.value("characters").toInt())
                .arg(stats.value("characters_without_spaces").toInt())
                .arg(stats.value("paragraphs").toInt())
                .arg(stats.value("sections").toInt())
                .arg(stats.value("tables").toInt())
                .arg(stats.value("images").toInt()));
    }
    void checkSpelling() {
        if (xml_.isEmpty()) { statusBar()->showMessage(QStringLiteral("Сначала откройте книгу"), 3000); return; }
        if (source_mode_) { QMessageBox::information(this, QStringLiteral("Проверка орфографии"), QStringLiteral("Проверка доступна в режиме книги, чтобы XML-теги не попадали в словарь.")); return; }
#ifdef Q_OS_WIN
        using Microsoft::WRL::ComPtr;
        const HRESULT initialized = CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED);
        const bool uninitialize = SUCCEEDED(initialized);
        struct ComUninitializer { bool active; ~ComUninitializer() { if (active) CoUninitialize(); } } cleanup{uninitialize};
        if (FAILED(initialized) && initialized != RPC_E_CHANGED_MODE) {
            QMessageBox::warning(this, QStringLiteral("Проверка орфографии"), QStringLiteral("Не удалось инициализировать системный словарь Windows."));
            return;
        }
        ComPtr<ISpellCheckerFactory> factory;
        HRESULT result = CoCreateInstance(__uuidof(SpellCheckerFactory), nullptr, CLSCTX_INPROC_SERVER,
            IID_PPV_ARGS(factory.GetAddressOf()));
        if (FAILED(result) || !factory) {
            QMessageBox::warning(this, QStringLiteral("Проверка орфографии"), QStringLiteral("Служба проверки орфографии Windows недоступна."));
            return;
        }
        QStringList languages;
        ComPtr<IEnumString> language_enumerator;
        if (SUCCEEDED(factory->get_SupportedLanguages(language_enumerator.GetAddressOf())) && language_enumerator) {
            for (;;) {
                LPOLESTR language = nullptr;
                ULONG fetched = 0;
                if (language_enumerator->Next(1, &language, &fetched) != S_OK || fetched == 0) break;
                languages.append(QString::fromWCharArray(language));
                CoTaskMemFree(language);
            }
        }
        if (languages.isEmpty()) {
            QMessageBox::information(this, QStringLiteral("Проверка орфографии"), QStringLiteral("Windows не нашла установленных словарей. Добавьте язык в настройках Windows и повторите проверку."));
            return;
        }
        const int preferred = languages.indexOf(QStringLiteral("ru-RU"));
        bool accepted = false;
        const QString language = QInputDialog::getItem(this, QStringLiteral("Язык проверки"), QStringLiteral("Словарь:"),
            languages, preferred >= 0 ? preferred : 0, false, &accepted);
        if (!accepted) return;
        ComPtr<ISpellChecker> checker;
        result = factory->CreateSpellChecker(reinterpret_cast<LPCWSTR>(language.utf16()), checker.GetAddressOf());
        if (FAILED(result) || !checker) {
            QMessageBox::warning(this, QStringLiteral("Проверка орфографии"), QStringLiteral("Не удалось открыть выбранный словарь."));
            return;
        }
        const QString text = editor_->toPlainText();
        ComPtr<IEnumSpellingError> errors;
        result = checker->Check(reinterpret_cast<LPCWSTR>(text.utf16()), errors.GetAddressOf());
        if (FAILED(result) || !errors) {
            QMessageBox::warning(this, QStringLiteral("Проверка орфографии"), QStringLiteral("Windows не смогла проверить текст этой книги."));
            return;
        }
        int issue_count = 0;
        int shift = 0;
        for (;;) {
            ComPtr<ISpellingError> error;
            if (errors->Next(error.GetAddressOf()) != S_OK || !error) break;
            ULONG raw_start = 0;
            ULONG raw_length = 0;
            if (FAILED(error->get_StartIndex(&raw_start)) || FAILED(error->get_Length(&raw_length))) continue;
            const int start = static_cast<int>(raw_start) + shift;
            const int length = static_cast<int>(raw_length);
            if (start < 0 || length <= 0 || start + length > editor_->document()->characterCount() - 1) continue;
            QTextCursor cursor(editor_->document());
            cursor.setPosition(start);
            cursor.setPosition(start + length, QTextCursor::KeepAnchor);
            const QString word = cursor.selectedText();
            editor_->setTextCursor(cursor);
            ComPtr<IEnumString> suggestions;
            QStringList candidates;
            if (SUCCEEDED(checker->Suggest(reinterpret_cast<LPCWSTR>(word.utf16()), suggestions.GetAddressOf())) && suggestions) {
                for (int i = 0; i < 8; ++i) {
                    LPOLESTR candidate = nullptr;
                    ULONG fetched = 0;
                    if (suggestions->Next(1, &candidate, &fetched) != S_OK || fetched == 0) break;
                    candidates.append(QString::fromWCharArray(candidate));
                    CoTaskMemFree(candidate);
                }
            }
            ++issue_count;
            QMessageBox choice(this);
            choice.setWindowTitle(QStringLiteral("Проверка орфографии"));
            choice.setText(QStringLiteral("Неизвестное слово: «%1»\nСловарь: %2").arg(word, language));
            auto *replace = choice.addButton(QStringLiteral("Исправить…"), QMessageBox::AcceptRole);
            auto *skip = choice.addButton(QStringLiteral("Пропустить"), QMessageBox::ActionRole);
            auto *stop = choice.addButton(QStringLiteral("Завершить"), QMessageBox::RejectRole);
            replace->setEnabled(!candidates.isEmpty());
            choice.exec();
            if (choice.clickedButton() == stop) break;
            if (choice.clickedButton() == replace) {
                bool selected = false;
                const QString replacement = QInputDialog::getItem(this, QStringLiteral("Исправление слова"), QStringLiteral("Заменить на:"), candidates, 0, false, &selected);
                if (selected) {
                    QTextCursor current(editor_->document());
                    current.setPosition(start);
                    current.setPosition(start + length, QTextCursor::KeepAnchor);
                    current.insertText(replacement);
                    shift += replacement.size() - length;
                }
            } else if (choice.clickedButton() != skip) break;
        }
        statusBar()->showMessage(QStringLiteral("Проверка орфографии завершена · найдено слов: %1").arg(issue_count), 5000);
#else
        QMessageBox::information(this, QStringLiteral("Проверка орфографии"), QStringLiteral("Системная проверка орфографии пока настроена для Windows."));
#endif
    }
    void saveScriptFolders() {
        QSettings settings(QStringLiteral("FB2Rust"), QStringLiteral("FB2RustQt"));
        settings.setValue(QStringLiteral("scriptFolders"), script_folders_);
    }
    void connectScriptFolder() {
        const QString path = QFileDialog::getExistingDirectory(this, QStringLiteral("Подключить папку скриптов"));
        if (path.isEmpty()) return;
        const QString clean_path = QDir::cleanPath(path);
        if (!script_folders_.contains(clean_path)) script_folders_.append(clean_path);
        saveScriptFolders();
    }
    void manageScriptFolders() {
        QMessageBox dialog(this);
        dialog.setWindowTitle(QStringLiteral("Папки скриптов"));
        dialog.setText(QStringLiteral("Подключённые папки формируют меню «Скрипты»."));
        auto *add_folder = dialog.addButton(QStringLiteral("Добавить папку…"), QMessageBox::ActionRole);
        auto *remove_folder = dialog.addButton(QStringLiteral("Отключить папку…"), QMessageBox::ActionRole);
        dialog.addButton(QMessageBox::Close);
        dialog.exec();
        if (dialog.clickedButton() == add_folder) connectScriptFolder();
        else if (dialog.clickedButton() == remove_folder) disconnectScriptFolder();
    }
    void disconnectScriptFolder() {
        if (script_folders_.isEmpty()) { statusBar()->showMessage(QStringLiteral("Нет подключённых папок скриптов"), 3000); return; }
        bool ok = false;
        const QString path = QInputDialog::getItem(this, QStringLiteral("Отключить папку скриптов"),
            QStringLiteral("Папка:"), script_folders_, 0, false, &ok);
        if (!ok) return;
        script_folders_.removeAll(path);
        saveScriptFolders();
    }
    void addScriptsFromFolder(QMenu *menu, const QString &path, int depth = 0) {
        if (depth > 16) return;
        const QDir directory(path);
        const QFileInfoList entries = directory.entryInfoList(QDir::Dirs | QDir::Files | QDir::NoDotAndDotDot,
            QDir::DirsFirst | QDir::Name);
        for (const QFileInfo &entry : entries) {
            if (entry.isDir()) {
                auto *folder = menu->addMenu(scriptEntryIcon(entry, true), entry.fileName());
                addScriptsFromFolder(folder, entry.absoluteFilePath(), depth + 1);
            } else if (entry.isFile() && entry.suffix().compare(QStringLiteral("js"), Qt::CaseInsensitive) == 0) {
                QAction *script = menu->addAction(scriptEntryIcon(entry, false), entry.completeBaseName());
                const QString file_path = entry.absoluteFilePath();
                connect(script, &QAction::triggered, this, [this, file_path] { runScript(file_path); });
            }
        }
    }
    QIcon scriptEntryIcon(const QFileInfo &entry, bool directory) const {
        QFileIconProvider icons;
        QStringList candidates;
        if (directory) {
            candidates << entry.absoluteFilePath() + QStringLiteral(".ico")
                       << QDir(entry.absoluteFilePath()).filePath(QStringLiteral("folder.ico"));
        } else {
            candidates << QDir(entry.absolutePath()).filePath(entry.completeBaseName() + QStringLiteral(".ico"));
        }
        for (const QString &path : candidates) if (QFileInfo::exists(path)) return QIcon(path);
        return icons.icon(entry);
    }
    void rebuildScriptMenu() {
        script_menu_->clear();
        for (const QString &path : script_folders_) {
            const QFileInfo folder_info(path);
            const QString title = folder_info.fileName().isEmpty() ? path : folder_info.fileName();
            auto *folder = script_menu_->addMenu(scriptEntryIcon(folder_info, true), title);
            addScriptsFromFolder(folder, path);
        }
    }
    void runScript(const QString &path) {
        if (script_run_) { statusBar()->showMessage(QStringLiteral("Дождитесь завершения текущего скрипта"), 3000); return; }
        if (xml_.isEmpty()) { statusBar()->showMessage(QStringLiteral("Сначала откройте книгу"), 3000); return; }
        QString source = source_mode_ ? xml_editor_->toPlainText() : xml_;
        if (!source_mode_) {
            const QByteArray old_xml = source.toUtf8();
            const QByteArray text = editor_->toPlainText().toUtf8();
            char *synced = fb2_rust_update(old_xml.constData(), text.constData());
            if (!synced) { QMessageBox::warning(this, QStringLiteral("Скрипт"), QStringLiteral("Не удалось синхронизировать текущий текст с FB2.")); return; }
            source = QString::fromUtf8(synced);
            fb2_rust_string_free(synced);
        }
        const QByteArray source_bytes = source.toUtf8();
        const QByteArray script_path = path.toUtf8();
        auto state = std::make_shared<ScriptRunState>();
        state->source = source;
        script_run_ = state;
        if (script_menu_) script_menu_->setEnabled(false);
        script_poll_timer_->start();
        std::thread([state, source_bytes, script_path] {
            char *raw = fb2_rust_run_script(source_bytes.constData(), script_path.constData());
            if (raw) {
                state->result = QByteArray(raw);
                fb2_rust_string_free(raw);
            }
            state->finished.store(true, std::memory_order_release);
        }).detach();
        statusBar()->showMessage(QStringLiteral("Выполняется скрипт %1…").arg(QFileInfo(path).completeBaseName()));
    }
    void pollScriptRun() {
        const auto state = script_run_;
        if (!state || !state->finished.load(std::memory_order_acquire)) return;
        script_poll_timer_->stop();
        script_run_.reset();
        if (script_menu_) script_menu_->setEnabled(true);
        if (state->result.isEmpty()) {
            QMessageBox::warning(this, QStringLiteral("Скрипт"), QStringLiteral("Не удалось прочитать или запустить скрипт."));
            return;
        }
        finishScript(state->result, state->source);
    }
    void finishScript(const QByteArray &raw, const QString &source) {
        const auto result = QJsonDocument::fromJson(raw).object();
        if (!result.value("ok").toBool()) {
            QMessageBox::warning(this, QStringLiteral("Ошибка скрипта"), result.value("error").toString());
            return;
        }
        const QString message = result.value("message").toString();
        if (message.startsWith(QStringLiteral("@review:"))) {
            if (source_mode_) {
                QMessageBox::information(this, QStringLiteral("Интерактивная обработка"), QStringLiteral("Переключитесь в режим книги, чтобы запустить этот инструмент."));
                return;
            }
            if (source != xml_) {
                xml_ = source;
                dirty_ = true;
                rebuildTree();
                refreshBlockInfo();
                updateBookInfo();
                refreshDescriptionFields();
            }
            const auto request = QJsonDocument::fromJson(message.mid(8).toUtf8()).object();
            if (request.contains(QStringLiteral("marker"))) {
                processMarkersWithOptions(request.value(QStringLiteral("marker")).toString(), request.value(QStringLiteral("clear")).toBool());
                return;
            }
            const int stage = request.value(QStringLiteral("stage")).toInt();
            if (stage >= 1 && stage <= 4) {
                int table_block = editor_->textCursor().blockNumber();
                if (table_block < 0 || table_block >= block_info_data_.size()
                    || block_info_data_.at(table_block).toObject().value(QStringLiteral("kind")).toString() != QStringLiteral("Таблица")) {
                    table_block = -1;
                    for (int i = 0; i < block_info_data_.size(); ++i) {
                        if (block_info_data_.at(i).toObject().value(QStringLiteral("kind")).toString() == QStringLiteral("Таблица")) { table_block = i; break; }
                    }
                }
                if (table_block < 0) { QMessageBox::information(this, QStringLiteral("Работа с таблицами"), QStringLiteral("В этой книге нет таблиц.")); return; }
                if (stage >= 1 && stage <= 3) {
                    const QByteArray current_xml = xml_.toUtf8();
                    char *raw_review = fb2_rust_table_review(current_xml.constData(), static_cast<size_t>(table_block), static_cast<size_t>(stage));
                    if (raw_review) {
                        const auto review = QJsonDocument::fromJson(QByteArray(raw_review)).object();
                        fb2_rust_string_free(raw_review);
                        const QString summary = review.value(QStringLiteral("message")).toString();
                        if (QMessageBox::question(this, QStringLiteral("Проверка таблиц"), summary + QStringLiteral("\n\nПрименить это изменение?"),
                            QMessageBox::Yes | QMessageBox::Cancel, QMessageBox::Cancel) == QMessageBox::Yes) {
                            const QString updated = review.value(QStringLiteral("xml")).toString();
                            const QByteArray updated_bytes = updated.toUtf8();
                            char *rendered = fb2_rust_render(updated_bytes.constData());
                            if (!rendered) { QMessageBox::warning(this, QStringLiteral("Проверка таблиц"), QStringLiteral("Результат не удалось отобразить.")); return; }
                            xml_ = updated;
                            loading_source_ = true;
                            editor_->setPlainText(QString::fromUtf8(rendered));
                            loading_source_ = false;
                            fb2_rust_string_free(rendered);
                            dirty_ = true;
                            rebuildTree(); refreshBlockInfo(); updateBookInfo(); refreshDescriptionFields();
                            statusBar()->showMessage(summary + QStringLiteral(" · сохраните книгу"), 5000);
                            return;
                        }
                    } else {
                        QString explanation;
                        if (stage == 1) explanation = QStringLiteral("Не найдена следующая совместимая таблица для объединения.");
                        else if (stage == 2) explanation = QStringLiteral("Автоматическое исправление названия не найдено. Проверьте абзац перед таблицей или первую строку таблицы.");
                        else explanation = QStringLiteral("Не найдена безопасная строка примечания во всю ширину таблицы.");
                        QMessageBox::information(this, QStringLiteral("Проверка таблиц"), explanation);
                    }
                }
                table_block_ = table_block;
                refreshTableEditor();
                property_tabs_->setCurrentWidget(table_page_);
                static const QStringList stage_names{
                    QStringLiteral("Объединение и структура ячеек"), QStringLiteral("Названия таблиц"),
                    QStringLiteral("Примечания к таблицам"), QStringLiteral("Заголовочные ячейки")};
                statusBar()->showMessage(QStringLiteral("Открыта таблица для этапа: %1").arg(stage_names.at(stage - 1)), 6000);
                return;
            }
            QMessageBox::information(this, QStringLiteral("Скрипт"), QStringLiteral("Неизвестный запрос на интерактивную обработку."));
            return;
        }
        const QString updated_xml = result.value("xml").toString();
        const QByteArray updated_bytes = updated_xml.toUtf8();
        char *rendered = fb2_rust_render(updated_bytes.constData());
        if (!rendered) { QMessageBox::warning(this, QStringLiteral("Скрипт"), QStringLiteral("Результат скрипта не является корректной книгой FB2.")); return; }
        const QString text = QString::fromUtf8(rendered);
        fb2_rust_string_free(rendered);
        const int old_block = editor_->textCursor().blockNumber();
        const int old_column = editor_->textCursor().positionInBlock();
        xml_ = updated_xml;
        source_mode_ = false;
        loading_source_ = true;
        editor_->setPlainText(text);
        loading_source_ = false;
        editor_stack_->setCurrentWidget(editor_);
        const QTextBlock block = editor_->document()->findBlockByLineNumber(qBound(0, old_block, editor_->document()->blockCount() - 1));
        QTextCursor cursor(block);
        cursor.setPosition(block.position() + qMin(old_column, block.text().size()));
        editor_->setTextCursor(cursor);
        dirty_ = true;
        rebuildTree();
        refreshBlockInfo();
        updateBookInfo();
        refreshDescriptionFields();
        statusBar()->showMessage(message.isEmpty() ? QStringLiteral("Скрипт выполнен · сохраните книгу") : message, 6000);
    }

    void embedImageFile() {
        const int block = editor_->textCursor().blockNumber();
        if (block < 0 || block >= block_info_data_.size()
            || block_info_data_.at(block).toObject().value("kind").toString() != QStringLiteral("Рисунок")) {
            statusBar()->showMessage(QStringLiteral("Поставьте курсор на строку рисунка"), 3000);
            return;
        }
        const QString path = QFileDialog::getOpenFileName(this, QStringLiteral("Встроить изображение"), QString(),
            QStringLiteral("Изображения (*.png *.jpg *.jpeg *.gif *.bmp *.webp *.svg);;Все файлы (*.*)"));
        if (path.isEmpty()) return;
        QFile file(path);
        if (!file.open(QIODevice::ReadOnly)) { QMessageBox::warning(this, QStringLiteral("Изображение"), file.errorString()); return; }
        if (file.size() > 64 * 1024 * 1024) { QMessageBox::warning(this, QStringLiteral("Изображение"), QStringLiteral("Размер файла превышает 64 МБ.")); return; }
        const QByteArray encoded = file.readAll().toBase64();
        const QByteArray source = xml_.toUtf8();
        const QByteArray id = QStringLiteral("img_%1").arg(QUuid::createUuid().toString(QUuid::WithoutBraces).remove(QLatin1Char('-'))).toUtf8();
        const QByteArray content_type = QMimeDatabase().mimeTypeForFile(path, QMimeDatabase::MatchContent).name().toUtf8();
        char *updated = fb2_rust_embed_image(source.constData(), static_cast<size_t>(block), id.constData(), content_type.constData(), encoded.constData());
        if (!updated) { QMessageBox::warning(this, QStringLiteral("Изображение"), QStringLiteral("Не удалось встроить изображение в книгу.")); return; }
        xml_ = QString::fromUtf8(updated);
        fb2_rust_string_free(updated);
        const QByteArray updated_bytes = xml_.toUtf8();
        char *rendered = fb2_rust_render(updated_bytes.constData());
        if (rendered) {
            loading_source_ = true;
            editor_->setPlainText(QString::fromUtf8(rendered));
            loading_source_ = false;
            fb2_rust_string_free(rendered);
        }
        dirty_ = true;
        rebuildTree();
        refreshBlockInfo();
        statusBar()->showMessage(QStringLiteral("Изображение встроено · сохраните книгу"), 3500);
    }
    void insertImageFile() {
        if (source_mode_ || xml_.isEmpty()) { statusBar()->showMessage(QStringLiteral("Вставка рисунка доступна в режиме книги"), 3000); return; }
        const int block = editor_->textCursor().blockNumber();
        const QString path = QFileDialog::getOpenFileName(this, QStringLiteral("Вставить изображение"), QString(),
            QStringLiteral("Изображения (*.png *.jpg *.jpeg *.gif *.bmp *.webp *.svg);;Все файлы (*.*)"));
        if (path.isEmpty()) return;
        QFile file(path);
        if (!file.open(QIODevice::ReadOnly)) { QMessageBox::warning(this, QStringLiteral("Изображение"), file.errorString()); return; }
        if (file.size() > 64 * 1024 * 1024) { QMessageBox::warning(this, QStringLiteral("Изображение"), QStringLiteral("Размер файла превышает 64 МБ.")); return; }
        const QByteArray encoded_data = file.readAll().toBase64();
        const QByteArray old_xml = xml_.toUtf8();
        const QByteArray text = editor_->toPlainText().toUtf8();
        char *synced = fb2_rust_update(old_xml.constData(), text.constData());
        if (!synced) { QMessageBox::warning(this, QStringLiteral("Изображение"), QStringLiteral("Не удалось синхронизировать текущую книгу.")); return; }
        const QByteArray id = QStringLiteral("img_%1").arg(QUuid::createUuid().toString(QUuid::WithoutBraces).remove(QLatin1Char('-'))).toUtf8();
        const QByteArray content_type = QMimeDatabase().mimeTypeForFile(path, QMimeDatabase::MatchContent).name().toUtf8();
        char *updated = fb2_rust_insert_image(synced, static_cast<size_t>(block), id.constData(), content_type.constData(), encoded_data.constData());
        fb2_rust_string_free(synced);
        if (!updated) { statusBar()->showMessage(QStringLiteral("Поставьте курсор на абзац внутри секции"), 3500); return; }
        xml_ = QString::fromUtf8(updated); fb2_rust_string_free(updated);
        const QByteArray bytes = xml_.toUtf8();
        char *rendered = fb2_rust_render(bytes.constData());
        if (!rendered) { QMessageBox::critical(this, QStringLiteral("Изображение"), QStringLiteral("Вставленное изображение не удалось отобразить.")); return; }
        loading_source_ = true; editor_->setPlainText(QString::fromUtf8(rendered)); loading_source_ = false;
        fb2_rust_string_free(rendered);
        const QTextBlock target = editor_->document()->findBlockByLineNumber(qBound(0, block + 1, editor_->document()->blockCount() - 1));
        editor_->setTextCursor(QTextCursor(target));
        dirty_ = true; rebuildTree(); refreshBlockInfo(); updateBookInfo(); refreshDescriptionFields();
        statusBar()->showMessage(QStringLiteral("Изображение добавлено во вложения и вставлено в текст · сохраните книгу"), 4500);
    }
    void insertInlineImageFile() {
        if (source_mode_ || xml_.isEmpty()) { statusBar()->showMessage(QStringLiteral("Встроенное изображение доступно в режиме книги"), 3500); return; }
        const QTextCursor cursor = editor_->textCursor();
        const int block = cursor.blockNumber();
        const QString block_text = cursor.block().text();
        const QString prefix_text = block_text.left(cursor.positionInBlock());
        const int visible_position = prefix_text.toUcs4().size();
        const int image_markers_before = prefix_text.count(QChar::ObjectReplacementCharacter);
        const size_t char_position = static_cast<size_t>(qMax(0, visible_position - image_markers_before));
        const QString path = QFileDialog::getOpenFileName(this, QStringLiteral("Вставить изображение в абзац"), QString(),
            QStringLiteral("Изображения (*.png *.jpg *.jpeg *.gif *.bmp *.webp *.svg);;Все файлы (*.*)"));
        if (path.isEmpty()) return;
        QFile file(path);
        if (!file.open(QIODevice::ReadOnly)) { QMessageBox::warning(this, QStringLiteral("Встроенное изображение"), file.errorString()); return; }
        if (file.size() > 64 * 1024 * 1024) { QMessageBox::warning(this, QStringLiteral("Встроенное изображение"), QStringLiteral("Размер файла превышает 64 МБ.")); return; }
        const QByteArray encoded_data = file.readAll().toBase64();
        const QByteArray old_xml = xml_.toUtf8();
        const QByteArray text = editor_->toPlainText().toUtf8();
        char *synced = fb2_rust_update(old_xml.constData(), text.constData());
        if (!synced) { QMessageBox::warning(this, QStringLiteral("Встроенное изображение"), QStringLiteral("Не удалось синхронизировать текущий текст с FB2.")); return; }
        const QByteArray id = QStringLiteral("img_%1").arg(QUuid::createUuid().toString(QUuid::WithoutBraces).remove(QLatin1Char('-'))).toUtf8();
        const QByteArray content_type = QMimeDatabase().mimeTypeForFile(path, QMimeDatabase::MatchContent).name().toUtf8();
        char *updated = fb2_rust_insert_inline_image(synced, static_cast<size_t>(block), char_position,
            id.constData(), content_type.constData(), encoded_data.constData());
        fb2_rust_string_free(synced);
        if (!updated) { QMessageBox::warning(this, QStringLiteral("Встроенное изображение"), QStringLiteral("Выберите абзац, заголовок, строфу или блок автора.")); return; }
        xml_ = QString::fromUtf8(updated); fb2_rust_string_free(updated);
        const QByteArray bytes = xml_.toUtf8();
        char *rendered = fb2_rust_render(bytes.constData());
        if (!rendered) { QMessageBox::critical(this, QStringLiteral("Встроенное изображение"), QStringLiteral("Результат не удалось отобразить.")); return; }
        loading_source_ = true; editor_->setPlainText(QString::fromUtf8(rendered)); loading_source_ = false;
        fb2_rust_string_free(rendered);
        refreshBlockInfo();
        const QTextBlock target = editor_->document()->findBlockByLineNumber(qBound(0, block, editor_->document()->blockCount() - 1));
        QTextCursor next(target);
        next.setPosition(target.position() + qMin(cursor.positionInBlock() + 1, target.text().size()));
        editor_->setTextCursor(next);
        dirty_ = true; rebuildTree(); updateBookInfo(); refreshDescriptionFields();
        statusBar()->showMessage(QStringLiteral("Встроенное изображение добавлено · сохраните книгу"), 4500);
    }
    void addBinaryObject() {
        if (source_mode_ || xml_.isEmpty()) { statusBar()->showMessage(QStringLiteral("Добавление вложения доступно в режиме книги"), 3500); return; }
        const QString path = QFileDialog::getOpenFileName(this, QStringLiteral("Добавить бинарный объект"));
        if (path.isEmpty()) return;
        QFile file(path);
        if (!file.open(QIODevice::ReadOnly)) { QMessageBox::warning(this, QStringLiteral("Бинарный объект"), file.errorString()); return; }
        if (file.size() > 64 * 1024 * 1024) { QMessageBox::warning(this, QStringLiteral("Бинарный объект"), QStringLiteral("Размер файла превышает 64 МБ.")); return; }
        const QByteArray encoded_data = file.readAll().toBase64();
        const QByteArray old_xml = xml_.toUtf8();
        const QByteArray text = editor_->toPlainText().toUtf8();
        char *synced = fb2_rust_update(old_xml.constData(), text.constData());
        if (!synced) { QMessageBox::warning(this, QStringLiteral("Бинарный объект"), QStringLiteral("Не удалось синхронизировать текущую книгу.")); return; }
        const QByteArray id = QStringLiteral("bin_%1").arg(QUuid::createUuid().toString(QUuid::WithoutBraces).remove(QLatin1Char('-'))).toUtf8();
        const QByteArray content_type = QMimeDatabase().mimeTypeForFile(path, QMimeDatabase::MatchContent).name().toUtf8();
        char *updated = fb2_rust_add_binary(synced, id.constData(), content_type.constData(), encoded_data.constData());
        fb2_rust_string_free(synced);
        if (!updated) { QMessageBox::warning(this, QStringLiteral("Бинарный объект"), QStringLiteral("Не удалось добавить вложение в книгу.")); return; }
        xml_ = QString::fromUtf8(updated);
        fb2_rust_string_free(updated);
        dirty_ = true;
        statusBar()->showMessage(QStringLiteral("Бинарный объект добавлен как %1 · сохраните книгу").arg(QString::fromUtf8(id)), 5000);
    }
    void addSectionImage() {
        if (source_mode_ || xml_.isEmpty()) { statusBar()->showMessage(QStringLiteral("Изображение секции доступно в режиме книги"), 3500); return; }
        const int block = editor_->textCursor().blockNumber();
        const QString path = QFileDialog::getOpenFileName(this, QStringLiteral("Изображение секции"), QString(),
            QStringLiteral("Изображения (*.png *.jpg *.jpeg *.gif *.bmp *.webp *.svg);;Все файлы (*.*)"));
        if (path.isEmpty()) return;
        QFile file(path);
        if (!file.open(QIODevice::ReadOnly)) { QMessageBox::warning(this, QStringLiteral("Изображение секции"), file.errorString()); return; }
        if (file.size() > 64 * 1024 * 1024) { QMessageBox::warning(this, QStringLiteral("Изображение секции"), QStringLiteral("Размер файла превышает 64 МБ.")); return; }
        const QByteArray encoded_data = file.readAll().toBase64();
        const QByteArray old_xml = xml_.toUtf8();
        const QByteArray text = editor_->toPlainText().toUtf8();
        char *synced = fb2_rust_update(old_xml.constData(), text.constData());
        if (!synced) { QMessageBox::warning(this, QStringLiteral("Изображение секции"), QStringLiteral("Не удалось синхронизировать текущую книгу.")); return; }
        const QByteArray id = QStringLiteral("img_%1").arg(QUuid::createUuid().toString(QUuid::WithoutBraces).remove(QLatin1Char('-'))).toUtf8();
        const QByteArray content_type = QMimeDatabase().mimeTypeForFile(path, QMimeDatabase::MatchContent).name().toUtf8();
        char *updated = fb2_rust_insert_section_image(synced, static_cast<size_t>(block), id.constData(), content_type.constData(), encoded_data.constData());
        fb2_rust_string_free(synced);
        if (!updated) { QMessageBox::warning(this, QStringLiteral("Изображение секции"), QStringLiteral("Не удалось добавить изображение в выбранную секцию.")); return; }
        xml_ = QString::fromUtf8(updated); fb2_rust_string_free(updated);
        const QByteArray bytes = xml_.toUtf8();
        char *rendered = fb2_rust_render(bytes.constData());
        if (!rendered) { QMessageBox::critical(this, QStringLiteral("Изображение секции"), QStringLiteral("Результат не удалось отобразить.")); return; }
        loading_source_ = true; editor_->setPlainText(QString::fromUtf8(rendered)); loading_source_ = false;
        fb2_rust_string_free(rendered);
        rebuildTree(); refreshBlockInfo(); updateBookInfo(); refreshDescriptionFields();
        statusBar()->showMessage(QStringLiteral("Изображение добавлено в начало секции · сохраните книгу"), 4500);
    }
    void chooseImageAttachment() {
        const int block = editor_->textCursor().blockNumber();
        if (block < 0 || block >= block_info_data_.size()
            || block_info_data_.at(block).toObject().value("kind").toString() != QStringLiteral("Рисунок")) {
            statusBar()->showMessage(QStringLiteral("Поставьте курсор на строку рисунка"), 3000);
            return;
        }
        const QByteArray source = xml_.toUtf8();
        char *raw = fb2_rust_image_list(source.constData());
        if (!raw) return;
        const auto files = QJsonDocument::fromJson(QByteArray(raw)).array();
        fb2_rust_string_free(raw);
        QStringList labels;
        QStringList ids;
        for (const auto &value : files) {
            const auto file = value.toObject();
            const QString id = file.value("id").toString();
            ids << id;
            labels << QStringLiteral("%1 (%2)").arg(id, file.value("content_type").toString());
        }
        if (labels.isEmpty()) { statusBar()->showMessage(QStringLiteral("В файле нет встроенных изображений"), 3500); return; }
        bool ok = false;
        const QString choice = QInputDialog::getItem(this, QStringLiteral("Выбрать рисунок"), QStringLiteral("Вложение:"), labels, 0, false, &ok);
        if (!ok) return;
        const int selected = labels.indexOf(choice);
        if (selected < 0) return;
        const QByteArray id = ids.at(selected).toUtf8();
        char *updated = fb2_rust_set_image(source.constData(), static_cast<size_t>(block), id.constData());
        if (!updated) { QMessageBox::warning(this, QStringLiteral("Рисунок"), QStringLiteral("Не удалось назначить вложение.")); return; }
        xml_ = QString::fromUtf8(updated);
        fb2_rust_string_free(updated);
        dirty_ = true;
        refreshBlockInfo();
        statusBar()->showMessage(QStringLiteral("Вложение назначено · сохраните книгу"), 3500);
    }
    void manageAttachments() {
        if (xml_.isEmpty()) { statusBar()->showMessage(QStringLiteral("Сначала откройте книгу"), 3000); return; }
        const QByteArray source = xml_.toUtf8();
        char *raw = fb2_rust_attachment_list(source.constData());
        if (!raw) { QMessageBox::warning(this, QStringLiteral("Вложения и ссылки"), QStringLiteral("Не удалось прочитать список вложений.")); return; }
        const auto files = QJsonDocument::fromJson(QByteArray(raw)).array();
        fb2_rust_string_free(raw);
        QDialog dialog(this);
        dialog.setWindowTitle(QStringLiteral("Вложения и ссылки"));
        dialog.resize(760, 440);
        auto *layout = new QVBoxLayout(&dialog);
        auto *table = new QTableWidget(&dialog);
        table->setColumnCount(4);
        table->setHorizontalHeaderLabels({QStringLiteral("ID"), QStringLiteral("Тип"), QStringLiteral("Ссылки"), QStringLiteral("Состояние")});
        table->horizontalHeader()->setSectionResizeMode(0, QHeaderView::Stretch);
        table->horizontalHeader()->setSectionResizeMode(1, QHeaderView::Stretch);
        table->horizontalHeader()->setSectionResizeMode(2, QHeaderView::ResizeToContents);
        table->horizontalHeader()->setSectionResizeMode(3, QHeaderView::ResizeToContents);
        table->setSelectionBehavior(QAbstractItemView::SelectRows);
        table->setSelectionMode(QAbstractItemView::SingleSelection);
        table->setEditTriggers(QAbstractItemView::NoEditTriggers);
        table->setRowCount(files.size());
        for (int i = 0; i < files.size(); ++i) {
            const auto file = files.at(i).toObject();
            table->setItem(i, 0, new QTableWidgetItem(file.value("id").toString()));
            table->setItem(i, 1, new QTableWidgetItem(file.value("content_type").toString()));
            table->setItem(i, 2, new QTableWidgetItem(QString::number(file.value("references").toInt())));
            table->setItem(i, 3, new QTableWidgetItem(file.value("locked").toBool() ? QStringLiteral("Проверить ID / ссылки") : QStringLiteral("Готово")));
        }
        layout->addWidget(table);
        auto *buttons = new QHBoxLayout;
        auto *rename = new QPushButton(QStringLiteral("Переименовать ID…"), &dialog);
        auto *remove = new QPushButton(QStringLiteral("Удалить неиспользуемое…"), &dialog);
        auto *close = new QPushButton(QStringLiteral("Закрыть"), &dialog);
        rename->setMinimumHeight(30);
        remove->setMinimumHeight(30);
        close->setMinimumHeight(30);
        buttons->addWidget(rename); buttons->addWidget(remove); buttons->addStretch(); buttons->addWidget(close);
        layout->addLayout(buttons);
        connect(close, &QPushButton::clicked, &dialog, &QDialog::accept);
        auto edit_attachment = [this, &dialog, table, files](bool deleting) {
            const int row = table->currentRow();
            if (row < 0 || row >= files.size()) { QMessageBox::information(&dialog, QStringLiteral("Вложения"), QStringLiteral("Выберите вложение.")); return; }
            const auto file = files.at(row).toObject();
            if (file.value("locked").toBool()) { QMessageBox::warning(&dialog, QStringLiteral("Вложения"), QStringLiteral("Вложение защищено: проверьте повторные ID, таблицу стилей и нестандартные ссылки.")); return; }
            if (deleting && file.value("references").toInt() != 0) { QMessageBox::warning(&dialog, QStringLiteral("Вложения"), QStringLiteral("Сначала удалите ссылки на это вложение.")); return; }
            QString id;
            if (deleting) {
                if (QMessageBox::question(&dialog, QStringLiteral("Удаление вложения"), QStringLiteral("Удалить вложение «%1» из книги?").arg(file.value("id").toString())) != QMessageBox::Yes) return;
            } else {
                bool ok = false;
                id = QInputDialog::getText(&dialog, QStringLiteral("Переименовать вложение"), QStringLiteral("Новый ID (ссылки обновятся):"), QLineEdit::Normal, file.value("id").toString(), &ok);
                if (!ok || id == file.value("id").toString()) return;
                if (id.isEmpty()) { QMessageBox::warning(&dialog, QStringLiteral("Вложения"), QStringLiteral("ID не может быть пустым.")); return; }
            }
            const QByteArray xml_bytes = xml_.toUtf8();
            const QByteArray id_bytes = id.toUtf8();
            char *updated = fb2_rust_attachment_edit(xml_bytes.constData(), static_cast<size_t>(row), id_bytes.constData());
            if (!updated) { QMessageBox::warning(&dialog, QStringLiteral("Вложения"), QStringLiteral("Операция невозможна: проверьте ID и ссылки на вложение.")); return; }
            xml_ = QString::fromUtf8(updated);
            fb2_rust_string_free(updated);
            dirty_ = true;
            rebuildTree(); refreshBlockInfo(); updateBookInfo(); refreshDescriptionFields();
            dialog.accept();
            statusBar()->showMessage(deleting ? QStringLiteral("Вложение удалено · сохраните книгу") : QStringLiteral("ID и внутренние ссылки обновлены · сохраните книгу"), 4500);
        };
        connect(rename, &QPushButton::clicked, &dialog, [edit_attachment] { edit_attachment(false); });
        connect(remove, &QPushButton::clicked, &dialog, [edit_attachment] { edit_attachment(true); });
        dialog.exec();
    }
    void processMarkers() {
        processMarkersWithOptions(QString(), true);
    }
    void processMarkersWithOptions(const QString &preferred_marker, bool remove_empty_before) {
        if (source_mode_ || xml_.isEmpty()) { statusBar()->showMessage(QStringLiteral("Маркеры доступны в режиме книги"), 3000); return; }
        const int cursor_block = editor_->textCursor().blockNumber();
        const QByteArray old_xml = xml_.toUtf8();
        const QByteArray text = editor_->toPlainText().toUtf8();
        char *synced = fb2_rust_update(old_xml.constData(), text.constData());
        if (!synced) { QMessageBox::warning(this, QStringLiteral("Маркеры"), QStringLiteral("Сначала исправьте неподдерживаемое изменение в книге.")); return; }
        char *raw = fb2_rust_marker_count(synced);
        if (!raw) { fb2_rust_string_free(synced); QMessageBox::warning(this, QStringLiteral("Маркеры"), QStringLiteral("Не удалось просканировать книгу.")); return; }
        const auto info = QJsonDocument::fromJson(QByteArray(raw)).object();
        fb2_rust_string_free(raw);
        const int count = info.value("count").toInt();
        if (count == 0) { fb2_rust_string_free(synced); statusBar()->showMessage(QStringLiteral("Списки с распознанными маркерами не найдены"), 3500); return; }
        QStringList examples;
        const auto items = info.value("items").toArray();
        for (int i = 0; i < qMin(5, items.size()); ++i) examples << QStringLiteral("• %1").arg(items.at(i).toObject().value("text").toString());
        const QStringList choices{QStringLiteral("•"), QStringLiteral("●"), QStringLiteral("○"), QStringLiteral("▪"), QStringLiteral("■"), QStringLiteral("□"), QStringLiteral("–"), QStringLiteral("—"), QStringLiteral("►"), QStringLiteral("◆"), QStringLiteral("◇"), QStringLiteral("✓")};
        QString marker = preferred_marker;
        if (marker.isEmpty()) {
            bool ok = false;
            marker = QInputDialog::getItem(this, QStringLiteral("Работа с маркерами"), QStringLiteral("Новый знак для %1 распознанных пунктов:").arg(count), choices, 0, false, &ok);
            if (!ok) { fb2_rust_string_free(synced); return; }
        }
        if (marker.size() != 1 || marker.front().isSpace()) { fb2_rust_string_free(synced); QMessageBox::warning(this, QStringLiteral("Работа с маркерами"), QStringLiteral("Задайте один непробельный знак.")); return; }
        const auto answer = QMessageBox::question(this, QStringLiteral("Подтверждение замены маркеров"),
            QStringLiteral("Заменить маркеры в %1 абзацах на «%2»?%3\n\nПримеры:\n%4")
                .arg(count).arg(marker, remove_empty_before ? QStringLiteral("\nУбирать пустые строки перед пунктами.") : QString()).arg(examples.join(QLatin1Char('\n'))),
            QMessageBox::Yes | QMessageBox::Cancel, QMessageBox::Cancel);
        if (answer != QMessageBox::Yes) { fb2_rust_string_free(synced); return; }
        const QByteArray marker_bytes = marker.toUtf8();
        char *result = fb2_rust_process_markers(synced, marker_bytes.constData(), remove_empty_before);
        fb2_rust_string_free(synced);
        if (!result) { statusBar()->showMessage(QStringLiteral("Маркеры уже соответствуют выбранным параметрам"), 3500); return; }
        const auto changed = QJsonDocument::fromJson(QByteArray(result)).object();
        fb2_rust_string_free(result);
        xml_ = changed.value("xml").toString();
        const QByteArray updated = xml_.toUtf8();
        char *rendered = fb2_rust_render(updated.constData());
        if (!rendered) { QMessageBox::critical(this, QStringLiteral("Маркеры"), QStringLiteral("Результат не удалось отобразить.")); return; }
        loading_source_ = true;
        editor_->setPlainText(QString::fromUtf8(rendered));
        loading_source_ = false;
        fb2_rust_string_free(rendered);
        const QTextBlock block = editor_->document()->findBlockByLineNumber(qBound(0, cursor_block, editor_->document()->blockCount() - 1));
        editor_->setTextCursor(QTextCursor(block));
        dirty_ = true;
        rebuildTree(); refreshBlockInfo(); updateBookInfo(); refreshDescriptionFields();
        statusBar()->showMessage(QStringLiteral("Маркеры заменены: %1 · пустых строк удалено: %2 · сохраните книгу")
            .arg(changed.value("changed").toInt()).arg(changed.value("removed").toInt()), 5500);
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
            item->setIcon(0, style()->standardIcon(QStyle::SP_DirClosedIcon));
            item->setData(0, Qt::UserRole, object.value("index").toInt());
            item->setData(0, Qt::UserRole + 1, depth);
            item->setData(0, Qt::UserRole + 2, object.value("sectionId").toInt());
            if (depth == 1) tree_->addTopLevelItem(item);
            else if (levels.size() >= depth - 1 && levels[depth - 2]) levels[depth - 2]->addChild(item);
            else tree_->addTopLevelItem(item);
            if (levels.size() < depth) levels.resize(depth);
            levels[depth - 1] = item;
            for (int i = depth; i < levels.size(); ++i) levels[i] = nullptr;
        }
        tree_->expandAll();
    }

    void selectTreeBlock(int block) {
        for (QTreeWidgetItemIterator it(tree_); *it; ++it) {
            if ((*it)->data(0, Qt::UserRole).toInt() == block) {
                tree_->setCurrentItem(*it);
                return;
            }
        }
    }

    void syncTreeToEditor() {
        if (!tree_ || block_info_data_.isEmpty()) return;
        if (tree_->selectedItems().size() > 1) return;
        const int block = editor_->textCursor().blockNumber();
        if (block < 0 || block >= block_info_data_.size()) return;
        const int depth = block_info_data_.at(block).toObject().value(QStringLiteral("depth")).toInt();
        QTreeWidgetItem *match = nullptr;
        int match_block = -1;
        int match_depth = -1;
        for (QTreeWidgetItemIterator it(tree_); *it; ++it) {
            const int item_block = (*it)->data(0, Qt::UserRole).toInt();
            const int item_depth = (*it)->data(0, Qt::UserRole + 1).toInt();
            if (item_block > block || item_depth > depth) continue;
            if (item_block > match_block || (item_block == match_block && item_depth > match_depth)) {
                match = *it;
                match_block = item_block;
                match_depth = item_depth;
            }
        }
        if (match && tree_->currentItem() != match) {
            const QSignalBlocker blocker(tree_);
            tree_->clearSelection();
            tree_->setCurrentItem(match);
            match->setSelected(true);
            tree_->scrollToItem(match, QAbstractItemView::PositionAtCenter);
        } else if (!match && tree_->currentItem()) {
            const QSignalBlocker blocker(tree_);
            tree_->clearSelection();
            tree_->setCurrentItem(nullptr);
        }
    }

    void refreshBlockInfo() {
        const QByteArray source = xml_.toUtf8();
        char *raw = fb2_rust_block_info(source.constData());
        block_info_data_ = raw ? QJsonDocument::fromJson(QByteArray(raw)).array() : QJsonArray();
        if (raw) fb2_rust_string_free(raw);
        for (int i = 0; i < block_info_data_.size(); ++i) {
            auto info = block_info_data_.at(i).toObject();
            if (info.value(QStringLiteral("kind")).toString() != QStringLiteral("Таблица")) continue;
            char *raw_table = fb2_rust_table_data(source.constData(), static_cast<size_t>(i));
            if (!raw_table) continue;
            info.insert(QStringLiteral("tableData"), QJsonDocument::fromJson(QByteArray(raw_table)).object());
            fb2_rust_string_free(raw_table);
            block_info_data_.replace(i, info);
        }
        if (visual_editor_) visual_editor_->setBlockInfo(block_info_data_);
        QTextBlock block = editor_->document()->begin();
        int index = 0;
        while (block.isValid() && index < block_info_data_.size()) {
            const auto info = block_info_data_.at(index).toObject();
            const QString kind = info.value("kind").toString();
            QTextBlockFormat block_format = block.blockFormat();
            block_format.setLeftMargin(info.value("depth").toInt() * 18.0);
            block_format.setTopMargin(info.value("heading").toBool() ? 9.0 : 3.0);
            block_format.setBottomMargin(info.value("heading").toBool() ? 7.0 : 3.0);
            block_format.setAlignment(Qt::AlignJustify);
            block_format.setTextIndent(36.0);
            QTextCursor block_cursor(block);
            QTextCharFormat character_format;
            if (info.value("heading").toBool()) {
                block_format.setAlignment(Qt::AlignCenter);
                block_format.setTextIndent(0.0);
                block_format.setLeftMargin(block_format.leftMargin() + 4.0);
                block_format.setRightMargin(block_format.rightMargin() + 4.0);
                block_format.setBackground(QColor(QStringLiteral("#009600")));
                character_format.setFontWeight(QFont::Bold);
                character_format.setFontPointSize(15.6);
                character_format.setForeground(QColor(Qt::white));
            } else if (kind == QStringLiteral("Цитата")) {
                block_format.setLeftMargin(block_format.leftMargin() + 24.0);
                block_format.setRightMargin(24.0);
                character_format.setForeground(QColor(QStringLiteral("#b46400")));
            } else if (kind == QStringLiteral("Эпиграф")) {
                block_format.setLeftMargin(block_format.leftMargin() + 96.0);
                character_format.setFontPointSize(9.6);
                character_format.setForeground(QColor(QStringLiteral("#0000f0")));
            } else if (kind == QStringLiteral("Подзаголовок")) {
                block_format.setAlignment(Qt::AlignCenter);
                block_format.setTextIndent(0.0);
                character_format.setFontWeight(QFont::Bold);
            } else if (kind == QStringLiteral("Автор")) {
                block_format.setLeftMargin(block_format.leftMargin() + 36.0);
                block_format.setTextIndent(0.0);
                character_format.setForeground(QColor(QStringLiteral("#c04040")));
            } else if (kind == QStringLiteral("Стих")) {
                block_format.setAlignment(Qt::AlignLeft);
                block_format.setBottomMargin(0.0);
                block_format.setTextIndent(36.0);
            } else if (kind == QStringLiteral("Таблица")) {
                block_format.setTextIndent(0.0);
                const auto table = info.value(QStringLiteral("tableData")).toObject();
                const int rows = table.value(QStringLiteral("rows")).toInt();
                if (rows > 0) {
                    block_format.setNonBreakableLines(true);
                    block_format.setLineHeight(rows * 30.0, QTextBlockFormat::FixedHeight);
                    block_format.setTopMargin(6.0);
                    block_format.setBottomMargin(6.0);
                }
                character_format.setFontPointSize(1.0);
                character_format.setForeground(QColor(0, 0, 0, 0));
            } else if (kind == QStringLiteral("Рисунок")) {
                block_format.setAlignment(Qt::AlignCenter);
                block_format.setTextIndent(0.0);
                character_format.setForeground(QColor(QStringLiteral("#476c86")));
            } else if (kind == QStringLiteral("Интервал")) {
                block_format.setTextIndent(0.0);
                block_format.setTopMargin(1.0);
                block_format.setBottomMargin(1.0);
            }
            if (!info.value("heading").toBool() && kind != QStringLiteral("Таблица")
                && kind != QStringLiteral("Рисунок") && kind != QStringLiteral("Автор")) {
                for (const auto &container_value : info.value(QStringLiteral("containers")).toArray()) {
                    const QString container = container_value.toObject().value(QStringLiteral("kind")).toString();
                    if (container == QStringLiteral("cite")) character_format.setForeground(QColor(QStringLiteral("#b46400")));
                    else if (container == QStringLiteral("epigraph")) character_format.setForeground(QColor(QStringLiteral("#0000f0")));
                    else if (container == QStringLiteral("annotation")) character_format.setForeground(QColor(QStringLiteral("#2c6b7b")));
                    else if (container == QStringLiteral("history")) character_format.setForeground(QColor(QStringLiteral("#ff1515")));
                }
            }
            block_cursor.setBlockFormat(block_format);
            block_cursor.select(QTextCursor::BlockUnderCursor);
            QTextCharFormat base_character_format;
            base_character_format.setFontFamily(QStringLiteral("Verdana"));
            base_character_format.setFontPointSize(12.0);
            base_character_format.setFontWeight(QFont::Normal);
            base_character_format.setFontItalic(false);
            base_character_format.setFontUnderline(false);
            base_character_format.setFontStrikeOut(false);
            base_character_format.setVerticalAlignment(QTextCharFormat::AlignNormal);
            base_character_format.setForeground(QColor(Qt::black));
            base_character_format.setBackground(Qt::transparent);
            block_cursor.mergeCharFormat(base_character_format);
            block_cursor.mergeCharFormat(character_format);
            // Apply the original FB2 inline markup to the Qt page. Rust exports
            // UTF-16 offsets so QTextCursor sees the same character ranges.
            const auto marks = info.value("marks").toArray();
            const int block_start = block.position();
            for (const auto &mark_value : marks) {
                const auto mark = mark_value.toObject();
                const int start = mark.value("start").toInt();
                const int end = mark.value("end").toInt();
                if (start < 0 || end <= start || end > block.length() - 1) continue;
                QTextCharFormat inline_format;
                const QString tag = mark.value("tag").toString();
                if (tag == QStringLiteral("strong")) {
                    inline_format.setFontWeight(QFont::Bold);
                } else if (tag == QStringLiteral("emphasis")) {
                    inline_format.setFontItalic(true);
                } else if (tag == QStringLiteral("underline")) {
                    inline_format.setFontUnderline(true);
                } else if (tag == QStringLiteral("strikethrough")) {
                    inline_format.setFontStrikeOut(true);
                } else if (tag == QStringLiteral("sup")) {
                    inline_format.setVerticalAlignment(QTextCharFormat::AlignSuperScript);
                    inline_format.setFontPointSize(8.0);
                } else if (tag == QStringLiteral("sub")) {
                    inline_format.setVerticalAlignment(QTextCharFormat::AlignSubScript);
                    inline_format.setFontPointSize(8.0);
                } else if (tag == QStringLiteral("code")) {
                    inline_format.setFontFamily(QStringLiteral("Consolas"));
                    inline_format.setBackground(QColor(QStringLiteral("#eeeeee")));
                } else if (tag == QStringLiteral("a")) {
                    inline_format.setForeground(QColor(QStringLiteral("#0000ee")));
                    inline_format.setFontUnderline(true);
                    if (mark.value("note").toBool()) {
                        inline_format.setVerticalAlignment(QTextCharFormat::AlignSuperScript);
                        inline_format.setFontPointSize(9.0);
                    }
                } else {
                    continue;
                }
                QTextCursor inline_cursor(editor_->document());
                inline_cursor.setPosition(block_start + start);
                inline_cursor.setPosition(block_start + end, QTextCursor::KeepAnchor);
                inline_cursor.mergeCharFormat(inline_format);
            }
            const auto refs = info.value("images").toArray();
            if (!refs.isEmpty()) {
                const QByteArray source = xml_.toUtf8();
                int next_inline_image = 0;
                for (const auto &ref : refs) {
                    const QByteArray reference = ref.toString().toUtf8();
                    char *raw_image = fb2_rust_image_data(source.constData(), reference.constData());
                    if (!raw_image) continue;
                    const auto image_data = QJsonDocument::fromJson(QByteArray(raw_image)).object();
                    fb2_rust_string_free(raw_image);
                    QImage image;
                    if (!image.loadFromData(QByteArray::fromBase64(image_data.value("data").toString().toLatin1()))) continue;
                    QString image_id = QString::fromUtf8(reference);
                    if (image_id.startsWith(QLatin1Char('#'))) image_id.remove(0, 1);
                    const QString resource_name = QStringLiteral("fb2-image:///%1").arg(image_id);
                    editor_->document()->addResource(QTextDocument::ImageResource, QUrl(resource_name), image);
                    QTextImageFormat image_format;
                    image_format.setName(resource_name);
                    if (kind == QStringLiteral("Рисунок") && !block.text().contains(QChar::ObjectReplacementCharacter)) {
                        block_cursor.select(QTextCursor::BlockUnderCursor);
                        block_cursor.removeSelectedText();
                        block_cursor.insertImage(image_format);
                    } else {
                        const int position = block.text().indexOf(QChar::ObjectReplacementCharacter, next_inline_image);
                        if (position < 0) continue;
                        QTextCursor image_cursor(block);
                        image_cursor.setPosition(block.position() + position);
                        image_cursor.setPosition(block.position() + position + 1, QTextCursor::KeepAnchor);
                        image_cursor.insertImage(image_format);
                        next_inline_image = position + 1;
                    }
                }
            }
            block = block.next();
            ++index;
        }
        const QTextCursor current_cursor = editor_->textCursor();
        if (current_cursor.blockNumber() >= 0 && current_cursor.blockNumber() < block_info_data_.size())
            updateBlockProperties(current_cursor, block_info_data_.at(current_cursor.blockNumber()).toObject());
        syncTreeToEditor();
    }

    void updateTablePlaceholder(const QString &label) {
        if (table_block_ < 0) return;
        QTextBlock block = editor_->document()->findBlockByLineNumber(table_block_);
        if (!block.isValid() || block.text() == label) return;
        QTextCursor cursor(block);
        cursor.setPosition(block.position());
        cursor.movePosition(QTextCursor::EndOfBlock, QTextCursor::KeepAnchor);
        cursor.insertText(label);
        dirty_ = true;
    }

    QJsonObject tableInfo() {
        if (table_block_ < 0) return {};
        const QByteArray source = xml_.toUtf8();
        char *raw = fb2_rust_table_data(source.constData(), static_cast<size_t>(table_block_));
        if (!raw) return {};
        const auto info = QJsonDocument::fromJson(QByteArray(raw)).object();
        fb2_rust_string_free(raw);
        return info;
    }

    void refreshTableEditor() {
        if (table_block_ < 0) return;
        property_tabs_->setCurrentWidget(table_page_);
        const auto info = tableInfo();
        if (info.isEmpty()) return;
        updateTablePlaceholder(info.value("label").toString());
        const QSignalBlocker blocker(table_editor_);
        table_editor_->clearSpans();
        table_editor_->clearContents();
        table_editor_->setRowCount(info.value("rows").toInt());
        table_editor_->setColumnCount(info.value("columns").toInt());
        for (const auto &value : info.value("cells").toArray()) {
            const auto cell = value.toObject();
            const int row = cell.value("row").toInt();
            const int column = cell.value("column").toInt();
            auto *item = new QTableWidgetItem(cell.value("text").toString());
            item->setData(Qt::UserRole, cell.value("row").toInt());
            item->setData(Qt::UserRole + 1, cell.value("cell").toInt());
            if (cell.value("heading").toBool()) item->setFont(QFont(item->font().family(), item->font().pointSize(), QFont::Bold));
            table_editor_->setItem(row, column, item);
            const int row_span = cell.value("rowspan").toInt();
            const int col_span = cell.value("colspan").toInt();
            if (row_span > 1 || col_span > 1) table_editor_->setSpan(row, column, row_span, col_span);
        }
        table_editor_->resizeColumnsToContents();
    }

    void tableCellChanged(QTableWidgetItem *item) {
        if (table_block_ < 0 || !item) return;
        const int row = item->data(Qt::UserRole).toInt();
        const int cell = item->data(Qt::UserRole + 1).toInt();
        const QByteArray source = xml_.toUtf8();
        const QByteArray text = item->text().toUtf8();
        char *updated = fb2_rust_table_set_cell(source.constData(), static_cast<size_t>(table_block_),
            static_cast<size_t>(row), static_cast<size_t>(cell), text.constData());
        if (!updated) { statusBar()->showMessage(QStringLiteral("Не удалось изменить ячейку"), 3000); return; }
        xml_ = QString::fromUtf8(updated);
        fb2_rust_string_free(updated);
        dirty_ = true;
        const auto info = tableInfo();
        updateTablePlaceholder(info.value("label").toString());
        refreshBlockInfo();
    }

    void tableAction(const QString &command) {
        if (table_block_ < 0) return;
        auto *item = table_editor_->currentItem();
        if (!item) { statusBar()->showMessage(QStringLiteral("Выберите ячейку таблицы"), 3000); return; }
        const int row = item->data(Qt::UserRole).toInt();
        const int cell = item->data(Qt::UserRole + 1).toInt();
        const QByteArray source = xml_.toUtf8();
        const QByteArray action = command.toUtf8();
        char *updated = fb2_rust_table_action(source.constData(), static_cast<size_t>(table_block_),
            static_cast<size_t>(row), static_cast<size_t>(cell), action.constData());
        if (!updated) { statusBar()->showMessage(QStringLiteral("Операция недоступна для выбранной ячейки"), 3500); return; }
        xml_ = QString::fromUtf8(updated);
        fb2_rust_string_free(updated);
        dirty_ = true;
        refreshBlockInfo();
        refreshTableEditor();
    }

    QTreeWidget *tree_ = nullptr;
    LinkTextEdit *visual_editor_ = nullptr;
    QTextEdit *editor_ = nullptr;
    QPlainTextEdit *xml_editor_ = nullptr;
    QStackedWidget *editor_stack_ = nullptr;
    QSplitter *page_splitter_ = nullptr;
    QSplitter *main_splitter_ = nullptr;
    QString path_;
    QString xml_;
    QString charset_ = QStringLiteral("UTF-8");
    QString lastFind_;
    bool lastFindRegex_ = false;
    bool lastFindCaseSensitive_ = false;
    bool lastFindWholeWord_ = false;
    QStringList find_history_;
    QStringList replace_history_;
    QLabel *block_info_ = nullptr;
    QLabel *book_info_ = nullptr;
    QLabel *mode_indicator_ = nullptr;
    QJsonArray block_info_data_;
    QLineEdit *title_editor_ = nullptr;
    QLineEdit *language_editor_ = nullptr;
    QLineEdit *authors_editor_ = nullptr;
    QLineEdit *genres_editor_ = nullptr;
    QPlainTextEdit *annotation_editor_ = nullptr;
    QPlainTextEdit *history_editor_ = nullptr;
    QTabWidget *property_tabs_ = nullptr;
    QMenu *script_menu_ = nullptr;
    QMenu *recent_menu_ = nullptr;
    QTimer *script_poll_timer_ = nullptr;
    std::shared_ptr<ScriptRunState> script_run_;
    QStringList script_folders_;
    QStringList recent_files_;
    QWidget *table_page_ = nullptr;
    QTableWidget *table_editor_ = nullptr;
    int table_block_ = -1;
    QString original_title_;
    QString original_language_;
    QString original_annotation_;
    QString original_history_;
    QColor section_guide_color_{QStringLiteral("#009600")};
    QHash<QString, QColor> container_guide_colors_{{QStringLiteral("cite"), QColor(QStringLiteral("#b46400"))},
        {QStringLiteral("epigraph"), QColor(QStringLiteral("#0000f0"))},
        {QStringLiteral("poem"), QColor(QStringLiteral("#202020"))},
        {QStringLiteral("stanza"), QColor(QStringLiteral("#ff1493"))},
        {QStringLiteral("annotation"), QColor(QStringLiteral("#2c6b7b"))},
        {QStringLiteral("history"), QColor(QStringLiteral("#ff1515"))},
        {QStringLiteral("table"), QColor(QStringLiteral("#008080"))}};
    int guide_width_ = 2;
    bool loading_fields_ = false;
    bool loading_source_ = false;
    bool source_mode_ = false;
    bool dirty_ = false;
};

int main(int argc, char **argv) {
    QApplication app(argc, argv);
    MainWindow window;
    window.show();
    return app.exec();
}
