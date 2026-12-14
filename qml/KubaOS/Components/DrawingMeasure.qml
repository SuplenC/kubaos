import QtQuick
import KubaOS.Components as K

// Measures what the app's icon at `source` draws into `K.Drawings`, then says so: an `IconTile`
// holds one while its icon is new, and lets it go. One that can't be read is never measured. It
// draws the icon on a canvas, which is how QML reads a picture's pixels, and shows nothing.
Item {
    id: root

    required property url source

    // The icon has been measured.
    signal measured

    Image {
        id: icon

        visible: false
        source: root.source
        asynchronous: true
        sourceSize: Qt.size(K.Drawings.measuredAt, K.Drawings.measuredAt)
        onStatusChanged: if (icon.status === Image.Ready)
            canvas.requestPaint()
    }

    Canvas {
        id: canvas

        readonly property real zoom: K.Drawings.measuredAt / Math.max(1, icon.implicitWidth, icon.implicitHeight)

        // Seen by the scene, so it paints, and never drawn.
        opacity: 0
        // design-allow(size): the pixels an icon is measured in, never drawn.
        width: Math.max(1, Math.round(icon.implicitWidth * canvas.zoom))
        // design-allow(size): the pixels an icon is measured in, never drawn.
        height: Math.max(1, Math.round(icon.implicitHeight * canvas.zoom))
        renderTarget: Canvas.Image
        renderStrategy: Canvas.Immediate
        onImageLoaded: canvas.requestPaint()
        onPaint: {
            if (icon.status !== Image.Ready)
                return;
            const ctx = canvas.getContext("2d");
            ctx.clearRect(0, 0, canvas.width, canvas.height);
            // HAZARD: a canvas draws in logical pixels and hands them back in device pixels: drawn at
            // its own size on a scaled screen, only the icon's top left corner would be read.
            const dpr = canvas.Window.window ? canvas.Window.window.devicePixelRatio : 1;
            ctx.drawImage(icon, 0, 0, canvas.width / dpr, canvas.height / dpr);
            // HAZARD: a canvas loads the item's picture again itself, which can take another turn
            // of the event loop, and draws nothing until then: read too early, the icon would be
            // kept as one that draws nothing.
            if (!canvas.isImageLoaded(icon.source))
                return;
            const pixels = ctx.getImageData(0, 0, canvas.width, canvas.height);
            K.Drawings.keep(root.source, K.Drawings.measure(pixels.data, pixels.width, pixels.height));
            root.measured();
        }
    }
}
