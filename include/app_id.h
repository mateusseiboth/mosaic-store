#pragma once
#include <QtCore/QDir>
#include <QtCore/QString>
#include <QtGui/QGuiApplication>
#include <QtNetwork/QNetworkAccessManager>
#include <QtNetwork/QNetworkDiskCache>
#include <QtQml/QQmlApplicationEngine>
#include <QtQml/QQmlNetworkAccessManagerFactory>

// O app id Wayland que o shell enxerga (ele casa com o nosso arquivo .desktop).
inline void set_desktop_file_name(const QString &name)
{
    QGuiApplication::setDesktopFileName(name);
}

// Ícones e capturas do Flathub ficam em disco (~/.cache/mosaic/store/images):
// reabrir a loja não baixa tudo de novo. O QML pede um gerenciador de rede
// por thread de carregamento; todos usam a mesma pasta.
class StoreNetworkFactory : public QQmlNetworkAccessManagerFactory
{
public:
    explicit StoreNetworkFactory(const QString &dir) : m_dir(dir) {}

    QNetworkAccessManager *create(QObject *parent) override
    {
        auto *manager = new QNetworkAccessManager(parent);
        auto *cache = new QNetworkDiskCache(manager);
        cache->setCacheDirectory(m_dir);
        cache->setMaximumCacheSize(qint64(100) * 1024 * 1024);
        manager->setCache(cache);
        return manager;
    }

private:
    QString m_dir;
};

inline void install_disk_cache(QQmlApplicationEngine &engine, const QString &dir)
{
    QDir().mkpath(dir);
    // A fábrica precisa viver enquanto o motor QML viver: o app inteiro.
    static StoreNetworkFactory factory(dir);
    engine.setNetworkAccessManagerFactory(&factory);
}
