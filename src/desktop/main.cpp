#include <draft-core.hpp>
#include <QDir>
#include <QFontDatabase>
#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQuickStyle>
#include <QQuickWindow>
#include <QImage>
#include <QTimer>
#include <QVariant>
#include <QtLogging>

namespace {
QString qstr(std::string_view value) {
    return QString::fromUtf8(value.data(), static_cast<qsizetype>(value.size()));
}
QString load_arad() {
    const QDir fonts(":/fonts/arad");
    QString family;
    for (const auto& file : fonts.entryList({QStringLiteral("*.ttf")}, QDir::Files)) {
        const int id = QFontDatabase::addApplicationFont(fonts.filePath(file));
        const auto families = QFontDatabase::applicationFontFamilies(id);
        if (!families.isEmpty() && (family.isEmpty() || file == QStringLiteral("arad-regular.ttf")))
            family = families.first();
    }
    return family;
}
class DraftController : public QObject {
    Q_OBJECT
    Q_PROPERTY(QVariantList champions READ champions CONSTANT)
    Q_PROPERTY(QVariantList picks READ picks NOTIFY draftChanged)
    Q_PROPERTY(QVariantList recommendations READ recommendations NOTIFY draftChanged)
    Q_PROPERTY(bool playerBlue READ playerBlue WRITE setPlayerBlue NOTIFY draftChanged)
public:
    DraftController() { rerank(); }
    QVariantList champions() const {
        QVariantList options;
        options.append(QVariantMap{{"en", "Unknown"}, {"fa", QStringLiteral("نامشخص")}});
        for (const auto& c : chercio::champions)
            options.append(QVariantMap{{"en", qstr(c.en)}, {"fa", qstr(c.fa)}});
        return options;
    }
    QVariantList picks() const {
        QVariantList out;
        for (const int id : draft_) out.append(id + 1);
        return out;
    }
    QVariantList recommendations() const { return ranked_; }
    bool playerBlue() const { return player_blue_; }
    void setPlayerBlue(bool blue) {
        if (player_blue_ == blue) return;
        player_blue_ = blue;
        refresh();
    }
    Q_INVOKABLE bool setPick(int slot, int combo_index) {
        if (slot < 0 || !chercio::set_pick(draft_, static_cast<std::size_t>(slot), combo_index - 1)) return false;
        refresh();
        return true;
    }
    Q_INVOKABLE void reset() { draft_ = chercio::fixture; refresh(); }
    Q_INVOKABLE void clear() { draft_.fill(chercio::empty); refresh(); }
signals:
    void draftChanged();
private:
    void refresh() { rerank(); emit draftChanged(); }
    void rerank() {
        ranked_.clear();
        for (const auto& pick : chercio::recommend(draft_, player_blue_)) {
            const auto& c = chercio::champions[static_cast<std::size_t>(pick.id)];
            const bool protected_pick = pick.protection >= 4 && c.range >= 2;
            const bool pressured = pick.threat >= 4;
            ranked_.append(QVariantMap{
                {"en", qstr(c.en)}, {"fa", qstr(c.fa)},
                {"reasonEn", protected_pick ? "Your team can protect a ranged pick." : "A plausible choice in the practice pool."},
                {"reasonFa", protected_pick ? QStringLiteral("تیمت از یک انتخاب دوربرد حمایت می‌کند.") : QStringLiteral("گزینه‌ای مناسب برای فهرست تمرینی.")},
                {"riskEn", pressured ? "Respect enemy dive." : "Unknown picks could change your options."},
                {"riskFa", pressured ? QStringLiteral("مراقب ورود مستقیم تیم حریف باش.") : QStringLiteral("انتخاب‌های نامشخص ممکن است نتیجه را تغییر دهند.")}
            });
        }
    }
    chercio::Draft draft_ = chercio::fixture;
    bool player_blue_ = true;
    QVariantList ranked_;
};
}
int main(int argc, char** argv) {
    QGuiApplication app(argc, argv);
    app.setApplicationName("Chercio");
    QQuickStyle::setStyle("Fusion");
    DraftController controller;
    QQmlApplicationEngine engine;
    const auto font_family = load_arad();
    const bool smoke = app.arguments().contains(QStringLiteral("--smoke-test"));
    if (smoke && font_family.isEmpty()) { qCritical("Arad failed to load"); return 2; }
    engine.setInitialProperties({{"draftController", QVariant::fromValue(static_cast<QObject*>(&controller))},
                                 {"aradFamily", font_family}});
    engine.loadFromModule("Chercio", "Main");
    if (engine.rootObjects().isEmpty()) return 1;
    auto* window = qobject_cast<QQuickWindow*>(engine.rootObjects().constFirst());
    if (!window) return 1;
    if (app.arguments().contains(QStringLiteral("--preview-fa"))) window->setProperty("persian", true);
    if (app.arguments().contains(QStringLiteral("--preview-compact"))) { window->setWidth(460); window->setHeight(730); }
    if (smoke) {
        const auto args = app.arguments();
        const auto preview_arg = args.indexOf(QStringLiteral("--preview-png"));
        if (preview_arg >= 0 && preview_arg + 1 >= args.size()) return 2;
        const auto preview_path = preview_arg >= 0 ? args.at(preview_arg + 1) : QString{};
        QTimer::singleShot(400, &app, [&app, window, preview_path] {
            if (!preview_path.isEmpty() && !window->grabWindow().save(preview_path)) app.exit(3);
            else app.quit();
        });
    }
    return app.exec();
}
#include "main.moc"
