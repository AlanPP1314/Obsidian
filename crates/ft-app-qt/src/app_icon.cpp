// Qt Quick has no QML-level window icon property; set it on the application
// object before the engine creates the window.
#include <QGuiApplication>
#include <QIcon>
#include <QString>

extern "C" void ft_set_window_icon()
{
    QIcon icon;
    // The .ico carries every size Windows asks for (16..256); keep the PNG as
    // a fallback for platforms where the ICO resource is unavailable.
    icon.addFile(QStringLiteral(":/qt/qml/Ft/App/assets/obsidian.ico"));
    icon.addFile(QStringLiteral(":/qt/qml/Ft/App/ui/app-icon.png"));
    QGuiApplication::setWindowIcon(icon);
}
