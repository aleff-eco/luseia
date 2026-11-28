import QtQuick
import QtCore
import QtQuick.Layouts
import QtQuick.Shapes
import org.kde.plasma.plasmoid
import org.kde.plasma.components as PlasmaComponents
import org.kde.plasma.plasma5support as P5Support
import org.kde.kirigami as Kirigami

PlasmoidItem {
    id: root
    property var datos: ({})
    property double ahora: Date.now() / 1000
    property bool cargando: false
    property bool closeGo: false
    readonly property var servicios: Object.keys(datos)
    readonly property bool circulo: Plasmoid.configuration.circulo
    readonly property bool libre: Plasmoid.configuration.libre
    readonly property string iconos: StandardPaths.writableLocation(StandardPaths.GenericDataLocation) + "/ai-uso/iconos/"
    readonly property color texto: Kirigami.Theme.textColor
    readonly property color pista: Qt.rgba(texto.r, texto.g, texto.b, 0.12)
    readonly property int duracion: Kirigami.Units.longDuration
    readonly property bool es: (Qt.locale().uiLanguages[0] || Qt.locale().name).startsWith("es")

    function t(es, en) { return root.es ? es : en }

    function valor(v) { return v === null || v === undefined ? null : (libre ? 100 - v : v) }
    function pct(v) { const x = valor(v); return x === null ? "–" : Math.round(x) + "%" }
    function tono(v) {
        if (v === null || v === undefined) return Kirigami.Theme.disabledTextColor
        return v >= 95 ? Kirigami.Theme.negativeTextColor : v >= 80 ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.highlightColor
    }
    function falta(t) {
        if (!t) return ""
        const m = Math.max(0, Math.round((t - ahora) / 60))
        const d = Math.floor(m / 1440), h = Math.floor(m % 1440 / 60)
        const fecha = new Date(t * 1000)
        const hora = fecha.toLocaleString(Qt.locale(Qt.locale().uiLanguages[0] || ""), d > 0 ? "ddd HH:mm" : "HH:mm")
        return (d > 0 ? d + " d " + h + " h" : h > 0 ? h + " h " + m % 60 + " min" : m + " min") + " · " + hora
    }
    function hace(d) {
        if (d.viejo) return t("Sin conexión", "Offline")
        if (!d.actualizado) return t("Sin datos", "No data")
        const m = Math.round((ahora - d.actualizado) / 60)
        return m < 1 ? t("Ahora", "Now") : t("Hace " + m + " min", m + " min ago")
    }
    function actualizar(forzar) {
        cargando = true
        exe.connectSource("$HOME/.local/bin/ai-uso --json" + (forzar ? " --forzar" : "") + " --t" + Date.now())
        exe.connectSource("$HOME/.local/bin/close-go estado --t" + Date.now())
    }
    function cambiarCloseGo(activar) {
        closeGo = activar
        exe.connectSource("$HOME/.local/bin/close-go " + (activar ? "on" : "off") + " --t" + Date.now())
    }

    preferredRepresentation: compactRepresentation
    switchWidth: Kirigami.Units.gridUnit * 12
    switchHeight: Kirigami.Units.gridUnit * 12
    toolTipMainText: t("Uso de IA", "AI usage") + (root.closeGo ? " · Close & Go" : "")
    toolTipSubText: servicios.map(n => n + "  " + pct((datos[n] || {}).sesion) + (libre ? t(" libre", " left") : t(" usado", " used"))).join("\n")

    P5Support.DataSource {
        id: exe
        engine: "executable"
        onNewData: (source, data) => {
            if (source.indexOf("close-go") >= 0) {
                root.closeGo = (data["stdout"] || "").trim() === "activo"
            } else {
                try { root.datos = JSON.parse(data["stdout"]) } catch (e) {}
                root.cargando = false
            }
            disconnectSource(source)
        }
    }

    Timer {
        interval: 180000; running: true; repeat: true; triggeredOnStart: true
        onTriggered: root.actualizar(false)
    }
    Timer {
        interval: 30000; running: true; repeat: true
        onTriggered: root.ahora = Date.now() / 1000
    }

    component Logo: Kirigami.Icon {
        required property string servicio
        source: root.iconos + servicio.toLowerCase() + "-symbolic.svg"
        isMask: true
        color: root.texto
    }

    component Anillo: Item {
        id: anillo
        required property string servicio
        property real valor: 0
        property color tono: Kirigami.Theme.highlightColor
        readonly property real grosor: Math.max(2, Math.round(width / 10))
        readonly property real radio: (width - grosor) / 2
        Behavior on valor { NumberAnimation { duration: root.duracion; easing.type: Easing.OutCubic } }

        Shape {
            anchors.fill: parent
            layer.enabled: true
            layer.samples: 4
            ShapePath {
                fillColor: "transparent"
                strokeColor: root.pista
                strokeWidth: anillo.grosor
                PathAngleArc {
                    centerX: anillo.width / 2; centerY: anillo.height / 2
                    radiusX: anillo.radio; radiusY: anillo.radio
                    startAngle: 0; sweepAngle: 360
                }
            }
            ShapePath {
                fillColor: "transparent"
                strokeColor: anillo.tono
                strokeWidth: anillo.grosor
                capStyle: ShapePath.RoundCap
                PathAngleArc {
                    centerX: anillo.width / 2; centerY: anillo.height / 2
                    radiusX: anillo.radio; radiusY: anillo.radio
                    startAngle: -90; sweepAngle: 3.6 * Math.min(100, anillo.valor)
                }
            }
        }
        Logo {
            servicio: anillo.servicio
            anchors.centerIn: parent
            width: Math.round(anillo.width * 0.5); height: width
        }
    }

    component Indicador: Item {
        id: ind
        required property string servicio
        property int tam: Kirigami.Units.iconSizes.small
        readonly property var d: root.datos[servicio] || {}
        implicitWidth: tam
        implicitHeight: tam
        opacity: d.viejo ? 0.5 : 1
        Behavior on opacity { NumberAnimation { duration: root.duracion } }

        Anillo {
            anchors.fill: parent
            visible: root.circulo
            servicio: ind.servicio
            valor: root.valor(ind.d.sesion) || 0
            tono: root.tono(ind.d.sesion)
        }
        Logo {
            anchors.fill: parent
            visible: !root.circulo
            servicio: ind.servicio
        }
    }

    component Barra: Item {
        id: barra
        property real valor: 0
        property color tono: Kirigami.Theme.highlightColor
        implicitHeight: 4
        Rectangle { anchors.fill: parent; radius: height / 2; color: root.pista }
        Rectangle {
            height: parent.height; radius: height / 2
            width: Math.max(barra.valor > 0 ? height : 0, parent.width * Math.min(100, barra.valor) / 100)
            color: barra.tono
            Behavior on width { NumberAnimation { duration: root.duracion; easing.type: Easing.OutCubic } }
        }
    }

    component Segmentado: Rectangle {
        id: seg
        required property var opciones
        property int actual: 0
        signal elegido(int i)
        readonly property real ancho: Kirigami.Units.gridUnit * 3.6
        implicitHeight: Kirigami.Units.gridUnit * 1.6
        implicitWidth: ancho * opciones.length + 4
        radius: height / 2
        color: root.pista

        Rectangle {
            y: 2; height: parent.height - 4
            width: seg.ancho
            x: 2 + seg.actual * seg.ancho
            radius: height / 2
            color: Kirigami.Theme.backgroundColor
            Behavior on x { NumberAnimation { duration: root.duracion; easing.type: Easing.OutCubic } }
        }
        Row {
            x: 2
            Repeater {
                model: seg.opciones
                MouseArea {
                    required property int index
                    required property string modelData
                    width: seg.ancho
                    height: seg.height
                    cursorShape: Qt.PointingHandCursor
                    onClicked: seg.elegido(index)
                    PlasmaComponents.Label {
                        anchors.centerIn: parent
                        text: parent.modelData
                        font.pointSize: Kirigami.Theme.smallFont.pointSize
                        font.weight: seg.actual === parent.index ? Font.DemiBold : Font.Normal
                        opacity: seg.actual === parent.index ? 1 : 0.7
                    }
                }
            }
        }
    }

    compactRepresentation: MouseArea {
        Layout.minimumWidth: fila.implicitWidth + Kirigami.Units.smallSpacing * 2
        Layout.preferredWidth: Layout.minimumWidth
        acceptedButtons: Qt.LeftButton | Qt.MiddleButton
        onClicked: mouse => mouse.button === Qt.MiddleButton ? root.actualizar(true) : (root.expanded = !root.expanded)

        RowLayout {
            id: fila
            anchors.centerIn: parent
            spacing: Kirigami.Units.largeSpacing

            Kirigami.Icon {
                visible: root.closeGo
                source: root.iconos + "closego-symbolic.svg"
                isMask: true
                color: root.texto
                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                Layout.preferredHeight: Kirigami.Units.iconSizes.small
            }

            Repeater {
                model: root.servicios
                RowLayout {
                    id: item
                    required property string modelData
                    readonly property var v: (root.datos[modelData] || {}).sesion
                    spacing: Kirigami.Units.smallSpacing
                    Indicador {
                        servicio: item.modelData
                        tam: root.circulo ? Kirigami.Units.iconSizes.smallMedium : Kirigami.Units.iconSizes.small
                    }
                    PlasmaComponents.Label {
                        visible: !root.circulo
                        text: root.pct(item.v)
                        color: item.v >= 80 ? root.tono(item.v) : root.texto
                        font.features: ({ "tnum": 1 })
                    }
                }
            }
        }
    }

    fullRepresentation: ColumnLayout {
        Layout.preferredWidth: Kirigami.Units.gridUnit * 17
        Layout.minimumWidth: Kirigami.Units.gridUnit * 17
        spacing: Kirigami.Units.largeSpacing * 2

        RowLayout {
            Layout.fillWidth: true
            Kirigami.Heading {
                text: root.t("Uso de IA", "AI usage")
                level: 4
                font.weight: Font.DemiBold
                Layout.fillWidth: true
            }
            PlasmaComponents.ToolButton {
                icon.name: "view-refresh-symbolic"
                display: PlasmaComponents.AbstractButton.IconOnly
                text: root.t("Actualizar", "Refresh")
                enabled: !root.cargando
                onClicked: root.actualizar(true)
                PlasmaComponents.ToolTip { text: root.t("Actualizar ahora", "Refresh now") }
            }
        }

        PlasmaComponents.Label {
            visible: root.servicios.length === 0
            text: root.t("Inicia sesión en Claude Code o Codex para ver tu uso", "Sign in to Claude Code or Codex to see your usage")
            wrapMode: Text.WordWrap
            opacity: 0.7
            Layout.fillWidth: true
        }

        Repeater {
            model: root.servicios
            ColumnLayout {
                id: tarjeta
                required property string modelData
                readonly property var d: root.datos[modelData] || {}
                Layout.fillWidth: true
                spacing: Kirigami.Units.largeSpacing

                RowLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.largeSpacing
                    Indicador {
                        servicio: tarjeta.modelData
                        tam: Kirigami.Units.iconSizes.medium
                    }
                    ColumnLayout {
                        spacing: 0
                        Layout.fillWidth: true
                        PlasmaComponents.Label {
                            text: tarjeta.modelData
                            font.weight: Font.DemiBold
                        }
                        PlasmaComponents.Label {
                            text: root.hace(tarjeta.d)
                            font: Kirigami.Theme.smallFont
                            opacity: 0.7
                        }
                    }
                    Item { Layout.fillWidth: true }
                    PlasmaComponents.Label {
                        text: root.pct(tarjeta.d.sesion)
                        font.pointSize: Kirigami.Theme.defaultFont.pointSize * 1.6
                        font.weight: Font.Medium
                        font.features: ({ "tnum": 1 })
                    }
                }

                Repeater {
                    model: [[root.t("Sesión", "Session"), "sesion", "reinicio"], [root.t("Semana", "Week"), "semana", "reinicio_semana"]]
                    ColumnLayout {
                        id: limite
                        required property var modelData
                        readonly property var v: tarjeta.d[modelData[1]]
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing
                        RowLayout {
                            Layout.fillWidth: true
                            PlasmaComponents.Label {
                                text: limite.modelData[0] + "  " + root.pct(limite.v)
                                font.pointSize: Kirigami.Theme.smallFont.pointSize
                                font.features: ({ "tnum": 1 })
                                Layout.fillWidth: true
                            }
                            PlasmaComponents.Label {
                                text: root.falta(tarjeta.d[limite.modelData[2]])
                                font.pointSize: Kirigami.Theme.smallFont.pointSize
                                font.features: ({ "tnum": 1 })
                                opacity: 0.7
                            }
                        }
                        Barra {
                            Layout.fillWidth: true
                            valor: root.valor(limite.v) || 0
                            tono: root.tono(limite.v)
                        }
                    }
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing
            Item {
                implicitWidth: Kirigami.Units.iconSizes.medium
                implicitHeight: Kirigami.Units.iconSizes.medium
                Kirigami.Icon {
                    anchors.centerIn: parent
                    width: Kirigami.Units.iconSizes.small; height: width
                    source: root.iconos + "closego-symbolic.svg"
                    isMask: true
                    color: root.closeGo ? Kirigami.Theme.highlightColor : root.texto
                }
            }
            ColumnLayout {
                spacing: 0
                Layout.fillWidth: true
                PlasmaComponents.Label {
                    text: "Close & Go"
                    font.weight: Font.DemiBold
                }
                PlasmaComponents.Label {
                    text: root.t("Sigue trabajando con la tapa cerrada", "Keep working with the lid closed")
                    font: Kirigami.Theme.smallFont
                    opacity: 0.7
                    Layout.fillWidth: true
                    elide: Text.ElideRight
                }
            }
            PlasmaComponents.Switch {
                checked: root.closeGo
                onToggled: root.cambiarCloseGo(checked)
            }
        }

        Item { Layout.fillHeight: true }

        RowLayout {
            Layout.fillWidth: true
            Segmentado {
                opciones: [root.t("Usado", "Used"), root.t("Libre", "Left")]
                actual: root.libre ? 1 : 0
                onElegido: i => Plasmoid.configuration.libre = i === 1
            }
            Item { Layout.fillWidth: true }
            Segmentado {
                opciones: [root.t("Número", "Number"), root.t("Círculo", "Ring")]
                actual: root.circulo ? 1 : 0
                onElegido: i => Plasmoid.configuration.circulo = i === 1
            }
        }
    }
}
