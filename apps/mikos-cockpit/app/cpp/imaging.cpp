#include "imaging.h"

#include <QtCore/QRect>
#include <QtGui/QImage>
#include <QtGui/QImageReader>

namespace {

// Sehr große Fotos (über 256 MB entpackt) lehnt Qt sonst ab.
void allowLargeImages()
{
    if (QImageReader::allocationLimit() != 0 && QImageReader::allocationLimit() < 1024) {
        QImageReader::setAllocationLimit(1024);
    }
}

} // namespace

namespace ds {

QSize imageSize(const QString &path)
{
    allowLargeImages();
    QImageReader reader(path);
    reader.setAutoTransform(true);
    QSize size = reader.size();
    if (!size.isValid()) {
        // manche Formate nennen ihre Größe erst nach dem Lesen
        const QImage image = reader.read();
        return image.isNull() ? QSize() : image.size();
    }
    if (reader.transformation().testFlag(QImageIOHandler::TransformationRotate90)) {
        size.transpose();
    }
    return size;
}

QString renderImage(const QString &source, int x, int y, int width, int height, int targetWidth, int targetHeight,
                    const QString &output)
{
    allowLargeImages();
    if (targetWidth <= 0 || targetHeight <= 0) {
        return QStringLiteral("Die Zielgröße ist ungültig.");
    }
    QImageReader reader(source);
    reader.setAutoTransform(true);
    const QImage image = reader.read();
    if (image.isNull()) {
        return QStringLiteral("Das Bild lässt sich nicht lesen: %1").arg(reader.errorString());
    }
    const QRect part = QRect(x, y, width, height).intersected(image.rect());
    if (part.isEmpty()) {
        return QStringLiteral("Der Ausschnitt liegt außerhalb des Bildes.");
    }
    const QImage result = image.copy(part).scaled(targetWidth, targetHeight, Qt::IgnoreAspectRatio, Qt::SmoothTransformation);
    if (result.isNull()) {
        return QStringLiteral("Das Bild ist zu groß für den Arbeitsspeicher.");
    }
    // Qualität 50: mittlere Kompression – deutlich schneller als die stärkste, kaum größere Datei
    if (!result.save(output, "PNG", 50)) {
        return QStringLiteral("Die Datei %1 lässt sich nicht schreiben.").arg(output);
    }
    return QString();
}

} // namespace ds
