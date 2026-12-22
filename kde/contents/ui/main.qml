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
    property bool ajustes: false
    property bool info: false
    property bool closeGoDisponible: true
    property bool closeGoOcupado: false
    property int closeGoRevision: 0
    property int peticion: 0
    property var pendientes: ({})
    property var renovar: ({})
    property var propio: ({})
    property var cuentas: ({})
    property var avisos: ({})
    property var errores: []
    property string prueba: ""
    property string errorSesion: ""
    property int origenArrastre: -1
    property int destinoArrastre: -1
    readonly property var sinSesion: Object.keys(cuentas).filter(n => cuentas[n].activa !== false && !cuentas[n].sesion && servicios.indexOf(n) < 0)
    readonly property var instalar: ({ Claude: "https://docs.anthropic.com/en/docs/claude-code/setup", Codex: "https://github.com/openai/codex" })
    readonly property var servicios: Object.keys(datos)
    readonly property var enBarra: servicios.filter(n => datos[n].barra !== false)
    readonly property bool circulo: Plasmoid.configuration.circulo
    readonly property int pestana: Plasmoid.configuration.pestana
    readonly property bool libre: Plasmoid.configuration.libre
    readonly property var metricas: [["cpu", "CPU", Plasmoid.configuration.verCpu], ["ram", "RAM", Plasmoid.configuration.verRam], ["gpu", "GPU", Plasmoid.configuration.verGpu]]
    readonly property var visibles: metricas.filter(m => m[2]).map(m => m[0])
    readonly property string iconos: StandardPaths.writableLocation(StandardPaths.GenericDataLocation) + "/luse/iconos/"
    readonly property color texto: Kirigami.Theme.textColor
    readonly property color pista: Qt.rgba(texto.r, texto.g, texto.b, 0.12)
    readonly property int duracion: Kirigami.Units.longDuration
    readonly property bool es: (Qt.locale().uiLanguages[0] || Qt.locale().name).startsWith("es")
    readonly property real altoMaximo: Math.max(Kirigami.Units.gridUnit * 16, Math.min(Kirigami.Units.gridUnit * 48, Screen.height - Kirigami.Units.gridUnit * 6))
    readonly property real ultimoError: errores.reduce((m, e) => Math.max(m, e.ts || 0), 0)
    readonly property bool erroresNuevos: ultimoError > Plasmoid.configuration.erroresVistos

    function t(es, en) { return root.es ? es : en }

    function valor(v) {
        if (typeof v !== "number" || !isFinite(v)) return null
        const x = Math.max(0, Math.min(100, v))
        return libre ? 100 - x : x
    }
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
    function vencida(d) {
        return (d.codigo === 401 || d.codigo === 403) && !(d.actualizado > (d.fallo || 0))
    }
    function hace(d) {
        if (vencida(d)) return t("Sesión vencida", "Session expired")
        if (d.viejo) return t("Sin conexión", "Offline")
        if (!d.actualizado) return t("Sin datos", "No data")
        const m = Math.round((ahora - d.actualizado) / 60)
        return m < 1 ? t("Ahora", "Now") : t("Hace " + m + " min", m + " min ago")
    }
    function lanzar(programa, args, extra) {
        const fuente = "$HOME/.local/bin/" + programa + " " + args + " --t" + Date.now() + "-" + (++peticion)
        pendientes[fuente] = Object.assign({ tipo: (programa === "close-go" ? "close-go " : "") + args.split(" ")[0], revision: closeGoRevision }, extra || {})
        exe.connectSource(fuente)
    }
    function actualizar(forzar) {
        cargando = true
        lanzar("luse", "--json" + (forzar ? " --forzar" : ""))
        if (!closeGoOcupado) lanzar("close-go", "estado")
    }
    function ai(args) {
        lanzar("luse", args)
    }
    function sh(v) {
        return "'" + String(v).replace(/'/g, "'\\''") + "'"
    }
    function json(cambios) {
        return sh(JSON.stringify(cambios))
    }
    function fallo(p, data, mostrar) {
        const mensaje = (data["stderr"] || "").trim().split("\n").pop() || p.tipo + " (" + data["exit code"] + ")"
        console.warn("LUSE " + p.tipo + ": " + mensaje)
        if (mostrar) { errorSesion = mensaje; limpiarError.restart() }
    }
    function leer(p, data, mostrar) {
        let r
        try { r = JSON.parse(data["stdout"]) } catch (e) {}
        if (r !== undefined && (data["exit code"] === 0 || (r && r.ok === false))) return r
        fallo(p, data, mostrar)
        return undefined
    }
    function editarCuenta(id, cambios) {
        const todo = {}
        todo[id] = cambios
        ai("--editar-cuentas " + json(todo))
    }
    function cambiarAvisos(cambios) {
        avisos = Object.assign({}, avisos, cambios)
        ai("--avisos-config " + json(cambios))
    }
    function cambiarRenovar(cambios) {
        renovar = Object.assign({}, renovar, cambios)
        ai("--renovar-config " + json(cambios))
        releer.restart()
    }
    function hora(h) { return (h % 24 < 10 ? "0" : "") + h % 24 + ":00" }
    function horaDe(ts) { return new Date(ts * 1000).toLocaleTimeString(Qt.locale(), "HH:mm") }
    function cuando(ts) {
        if (!ts) return ""
        const d = new Date(ts * 1000), hoy = new Date()
        const dias = Math.round((new Date(d).setHours(0, 0, 0, 0) - new Date(hoy).setHours(0, 0, 0, 0)) / 86400000)
        const dia = dias === 0 ? t("hoy", "today") : dias === 1 ? t("mañana", "tomorrow")
            : d.toLocaleDateString(Qt.locale(Qt.locale().uiLanguages[0] || ""), "ddd")
        return dia + " " + horaDe(ts)
    }
    function bytes(b) {
        if (b === null || b === undefined || isNaN(b)) return "–"
        return b >= 1073741824 ? (b / 1073741824).toFixed(1) + " GB" : Math.round(b / 1048576) + " MB"
    }
    function memoria(usada, total) {
        if ([usada, total].some(v => v === null || v === undefined || isNaN(v))) return "–"
        return total >= 1073741824 ? (usada / 1073741824).toFixed(1) + "/" + (total / 1073741824).toFixed(1) + " GB" : bytes(usada) + " / " + bytes(total)
    }
    function porcentaje(v) {
        if (v === null || v === undefined || isNaN(v)) return "–"
        if (v === 0) return "0%"
        return v > 0 && v < 0.01 ? "<0.01%" : (v < 10 ? v.toFixed(v < 1 ? 2 : 1) : Math.round(v)) + "%"
    }
    function restablecer() {
        Plasmoid.configuration.libre = false
        Plasmoid.configuration.circulo = false
        Plasmoid.configuration.verCpu = true
        Plasmoid.configuration.verRam = true
        Plasmoid.configuration.verGpu = true
        closeGo = false
        closeGoRevision++
        propio = ({})
        ai("--restablecer")
    }
    function cambiarCloseGo(activar) {
        if (closeGoOcupado) return
        const anterior = closeGo
        closeGo = activar
        closeGoOcupado = true
        closeGoRevision++
        lanzar("close-go", activar ? "on" : "off", { anterior: anterior })
    }

    preferredRepresentation: compactRepresentation
    switchWidth: Kirigami.Units.gridUnit * 12
    switchHeight: Kirigami.Units.gridUnit * 12
    toolTipMainText: "LUSE" + (root.closeGo ? " · Close & Go" : "")
    toolTipSubText: servicios.map(n => ((datos[n] || {}).etiqueta || n) + "  " + pct((datos[n] || {}).sesion) + (libre ? t(" libre", " left") : t(" usado", " used"))).join("\n")

    P5Support.DataSource {
        id: exe
        engine: "executable"
        onNewData: (source, data) => {
            const p = root.pendientes[source]
            delete root.pendientes[source]
            disconnectSource(source)
            if (!p) return
            const tipo = p.tipo
            const salida = (data["stdout"] || "").trim()
            let r
            if (tipo === "--errores" || tipo === "--borrar-errores") {
                r = root.leer(p, data)
                if (r !== undefined) root.errores = r || []
                if (root.info) Plasmoid.configuration.erroresVistos = root.ultimoError
            } else if (tipo === "close-go soporte") {
                if (data["exit code"] === 0) root.closeGoDisponible = salida !== "sin-tapa"
                else root.fallo(p, data)
            } else if (tipo === "close-go estado") {
                if (data["exit code"] !== 0 || (salida !== "activo" && salida !== "inactivo")) root.fallo(p, data)
                else if (p.revision === root.closeGoRevision && !root.closeGoOcupado) root.closeGo = salida === "activo"
            } else if (tipo === "close-go on" || tipo === "close-go off") {
                root.closeGoOcupado = false
                if (p.revision !== root.closeGoRevision) return
                if (data["exit code"] === 0) root.closeGo = salida === "activo"
                else { root.closeGo = p.anterior; root.fallo(p, data, true) }
            } else if (tipo === "--cuentas") {
                r = root.leer(p, data)
                if (r && typeof r === "object") {
                    root.cuentas = r
                    if (Object.keys(r).some(n => r[n].sesion && root.servicios.indexOf(n) < 0)) root.actualizar(true)
                }
            } else if (tipo === "--avisos-probar") {
                r = root.leer(p, data)
                root.prueba = r && r.ok ? root.t("Enviado", "Sent") : root.t("No se pudo enviar", "Could not send")
                limpiarPrueba.restart()
            } else if (tipo === "--avisos-estado" || tipo === "--avisos-config") {
                r = root.leer(p, data)
                if (r) root.avisos = r
            } else if (["--agregar-cuenta", "--eliminar-cuenta", "--usar-cuenta", "--activar-cuentas", "--editar-cuentas", "--ordenar-cuentas"].indexOf(tipo) >= 0) {
                r = root.leer(p, data, true)
                if (r) {
                    if (r.ok === false && r.mensaje) { root.errorSesion = r.mensaje; limpiarError.restart() }
                    if (r.ok === undefined) root.cuentas = r
                    else if (r.cuentas) root.cuentas = r.cuentas
                }
                if (tipo === "--agregar-cuenta") revisarCuentas.restart()
                root.ai("--cuentas")
                root.actualizar(tipo !== "--editar-cuentas" && tipo !== "--ordenar-cuentas")
                root.ai("--renovar-estado")
            } else if (tipo === "--iniciar-sesion") {
                r = root.leer(p, data, true)
                if (r) {
                    root.errorSesion = r.ok ? "" : (r.mensaje || "")
                    if (!r.ok) limpiarError.restart()
                }
                revisarCuentas.restart()
            } else if (tipo === "--abrir-terminal") {
                r = root.leer(p, data, true)
                if (r && !r.ok) { root.errorSesion = r.mensaje || ""; limpiarError.restart() }
            } else if (tipo === "--restablecer") {
                r = root.leer(p, data, true)
                if (r) root.renovar = r
                root.actualizar(true)
                root.ai("--recursos")
                root.ai("--avisos-estado")
            } else if (tipo === "--recursos") {
                r = root.leer(p, data)
                if (r) root.propio = r
            } else if (tipo === "--renovar-estado" || tipo === "--renovar-config") {
                r = root.leer(p, data)
                if (r) root.renovar = r
            } else if (tipo === "--json") {
                r = root.leer(p, data)
                if (r && typeof r === "object") root.datos = r
                root.cargando = false
            }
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
    Timer {
        id: limpiarError
        interval: 12000
        onTriggered: root.errorSesion = ""
    }
    Timer {
        id: limpiarPrueba
        interval: 4000
        onTriggered: root.prueba = ""
    }
    Timer {
        interval: 30000; running: root.expanded; repeat: true; triggeredOnStart: true
        onTriggered: { root.ai("--recursos"); root.ai("--renovar-estado"); root.ai("--cuentas"); root.ai("--avisos-estado"); root.ai("--errores") }
    }
    Timer {
        id: revisarCuentas
        interval: 15000
        repeat: true
        running: false
        property int veces: 0
        onRunningChanged: if (running) veces = 0
        onTriggered: {
            root.ai("--cuentas")
            if (++veces >= 20 || root.sinSesion.length === 0) stop()
        }
    }
    Timer {
        id: releer
        interval: 4000
        onTriggered: root.ai("--renovar-estado")
    }
    Loader {
        id: sistema
        source: "Sistema.qml"
        onLoaded: {
            item.activo = Qt.binding(() => root.expanded)
            item.gpu = Qt.binding(() => Plasmoid.configuration.verGpu)
        }
    }
    onExpandedChanged: if (!root.expanded) { ajustes = false; info = false }
    onInfoChanged: if (info) { ai("--errores"); Plasmoid.configuration.erroresVistos = ultimoError }
    Component.onCompleted: { lanzar("close-go", "soporte"); ai("--errores") }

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
        readonly property string tipo: d.servicio || (root.cuentas[servicio] || {}).servicio || servicio
        implicitWidth: tam
        implicitHeight: tam
        opacity: d.viejo ? 0.5 : 1
        Behavior on opacity { NumberAnimation { duration: root.duracion } }

        Anillo {
            anchors.fill: parent
            visible: root.circulo
            servicio: ind.tipo
            valor: root.valor(ind.d.sesion) || 0
            tono: root.tono(ind.d.sesion)
        }
        Logo {
            anchors.fill: parent
            visible: !root.circulo
            servicio: ind.tipo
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
        property real ancho: Kirigami.Units.gridUnit * 3.6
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
                visible: root.enBarra.length === 0
                source: root.iconos + "luse-symbolic.svg"
                isMask: true
                color: root.texto
                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                Layout.preferredHeight: Kirigami.Units.iconSizes.small
            }
            Kirigami.Icon {
                visible: root.closeGo
                source: root.iconos + "closego-symbolic.svg"
                isMask: true
                color: root.texto
                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                Layout.preferredHeight: Kirigami.Units.iconSizes.small
            }

            Repeater {
                model: root.enBarra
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
                        visible: (root.datos[item.modelData] || {}).multiple === true
                        text: (root.datos[item.modelData] || {}).iniciales || ""
                        font.pointSize: Kirigami.Theme.smallFont.pointSize
                        font.weight: Font.DemiBold
                        opacity: 0.8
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

    component Fila: RowLayout {
        id: fila
        property var fuente
        property string titulo
        property string subtitulo
        property bool activo: false
        property bool bloqueado: false
        signal cambiado(bool valor)
        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing
        Item {
            implicitWidth: Kirigami.Units.iconSizes.medium
            implicitHeight: Kirigami.Units.iconSizes.medium
            Kirigami.Icon {
                anchors.centerIn: parent
                width: Kirigami.Units.iconSizes.small; height: width
                source: fila.fuente
                isMask: true
                color: fila.activo ? Kirigami.Theme.highlightColor : root.texto
            }
        }
        ColumnLayout {
            spacing: 0
            Layout.fillWidth: true
            PlasmaComponents.Label {
                text: fila.titulo
                font.weight: Font.DemiBold
            }
            PlasmaComponents.Label {
                text: fila.subtitulo
                font: Kirigami.Theme.smallFont
                opacity: 0.7
                Layout.fillWidth: true
                elide: Text.ElideRight
            }
        }
        PlasmaComponents.Switch {
            checked: fila.activo
            enabled: !fila.bloqueado
            onToggled: fila.cambiado(checked)
        }
    }

    component Chip: Rectangle {
        id: chip
        property string texto
        property bool elegido: false
        property real anchoMaximo: Infinity
        signal pulsado()
        implicitHeight: Kirigami.Units.gridUnit * 1.6
        implicitWidth: Math.min(anchoMaximo, Math.max(implicitHeight, etiquetaChip.implicitWidth + Kirigami.Units.largeSpacing * 2))
        radius: height / 2
        color: elegido ? Kirigami.Theme.highlightColor : (zonaChip.containsMouse ? Qt.rgba(root.texto.r, root.texto.g, root.texto.b, 0.2) : root.pista)
        Behavior on color { ColorAnimation { duration: root.duracion } }
        PlasmaComponents.Label {
            id: etiquetaChip
            anchors.centerIn: parent
            width: Math.min(implicitWidth, chip.width - Kirigami.Units.largeSpacing * 2)
            elide: Text.ElideRight
            text: chip.texto
            font.pointSize: Kirigami.Theme.smallFont.pointSize
            font.weight: chip.elegido ? Font.DemiBold : Font.Normal
            color: chip.elegido ? Kirigami.Theme.highlightedTextColor : root.texto
        }
        MouseArea {
            id: zonaChip
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: chip.pulsado()
        }
    }

    component Seccion: PlasmaComponents.Label {
        font.pointSize: Kirigami.Theme.smallFont.pointSize
        font.weight: Font.DemiBold
        opacity: 0.6
        Layout.fillWidth: true
    }

    component Dato: PlasmaComponents.Label {
        font.pointSize: Kirigami.Theme.smallFont.pointSize
        font.features: ({ "tnum": 1 })
    }

    component Desplazable: PlasmaComponents.ScrollView {
        id: desplazable
        property real maximo: Infinity
        property alias espaciado: columnaDesplazable.spacing
        default property alias contenido: columnaDesplazable.data
        Layout.fillWidth: true
        Layout.preferredHeight: Math.min(columnaDesplazable.implicitHeight, Math.max(Kirigami.Units.gridUnit * 5, maximo))
        contentWidth: availableWidth
        PlasmaComponents.ScrollBar.horizontal.policy: PlasmaComponents.ScrollBar.AlwaysOff
        contentHeight: columnaDesplazable.implicitHeight
        ColumnLayout {
            id: columnaDesplazable
            width: desplazable.availableWidth
        }
    }

    component Pagina: ColumnLayout {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        opacity: visible ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: root.duracion; easing.type: Easing.OutCubic } }
    }

    fullRepresentation: ColumnLayout {
        id: completo
        Layout.preferredWidth: Kirigami.Units.gridUnit * 18
        Layout.minimumWidth: Kirigami.Units.gridUnit * 18
        Layout.minimumHeight: implicitHeight
        Layout.preferredHeight: implicitHeight
        Layout.maximumHeight: implicitHeight
        spacing: Kirigami.Units.largeSpacing * 2
        readonly property real espacio: root.altoMaximo - cabecera.implicitHeight - spacing

        RowLayout {
            id: cabecera
            Layout.fillWidth: true
            PlasmaComponents.ToolButton {
                visible: root.ajustes || root.info
                icon.name: "go-previous-symbolic"
                display: PlasmaComponents.AbstractButton.IconOnly
                text: root.t("Volver", "Back")
                onClicked: { root.ajustes = false; root.info = false }
            }
            Kirigami.Icon {
                visible: !root.ajustes && !root.info
                source: root.iconos + "luse.svg"
                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                Layout.preferredHeight: Kirigami.Units.iconSizes.small
            }
            Kirigami.Heading {
                text: root.ajustes ? root.t("Configuración", "Settings") : root.info ? root.t("Información", "About") : "LUSE"
                level: 4
                font.weight: Font.DemiBold
                Layout.fillWidth: true
            }
            PlasmaComponents.ToolButton {
                visible: !root.ajustes && !root.info
                icon.name: "view-refresh-symbolic"
                display: PlasmaComponents.AbstractButton.IconOnly
                text: root.t("Actualizar", "Refresh")
                enabled: !root.cargando
                onClicked: root.actualizar(true)
                PlasmaComponents.ToolTip { text: root.t("Actualizar ahora", "Refresh now") }
            }
            PlasmaComponents.ToolButton {
                visible: !root.ajustes && !root.info
                icon.name: "help-about-symbolic"
                display: PlasmaComponents.AbstractButton.IconOnly
                text: root.erroresNuevos ? root.t("Información: hay errores nuevos", "About: new errors") : root.t("Información", "About")
                onClicked: root.info = true
                PlasmaComponents.ToolTip { text: parent.text }
                Rectangle {
                    visible: root.erroresNuevos
                    width: Kirigami.Units.smallSpacing * 2; height: width; radius: width / 2
                    anchors.top: parent.top; anchors.right: parent.right
                    anchors.margins: Kirigami.Units.smallSpacing
                    color: Kirigami.Theme.negativeTextColor
                    border.color: Kirigami.Theme.backgroundColor
                    border.width: 1
                }
            }
            PlasmaComponents.ToolButton {
                visible: !root.ajustes && !root.info
                icon.name: "configure"
                display: PlasmaComponents.AbstractButton.IconOnly
                text: root.t("Configuración", "Settings")
                onClicked: root.ajustes = true
                PlasmaComponents.ToolTip { text: root.t("Configuración", "Settings") }
            }
        }

        Item {
            Layout.fillWidth: true
            implicitHeight: root.ajustes ? paginaAjustes.implicitHeight : root.info ? paginaInfo.implicitHeight : paginaPrincipal.implicitHeight

            Pagina {
                id: paginaPrincipal
                visible: !root.ajustes && !root.info
                spacing: Kirigami.Units.largeSpacing * 2

                PlasmaComponents.Label {
                    id: errorPrincipal
                    visible: root.errorSesion !== ""
                    text: root.errorSesion
                    textFormat: Text.PlainText
                    color: Kirigami.Theme.negativeTextColor
                    wrapMode: Text.WordWrap
                    Layout.fillWidth: true
                }
                PlasmaComponents.Label {
                    id: vacioPrincipal
                    visible: root.servicios.length === 0 && root.sinSesion.length === 0
                    text: root.t("Inicia sesión en Claude Code o Codex para ver tu uso", "Sign in to Claude Code or Codex to see your usage")
                    wrapMode: Text.WordWrap
                    opacity: 0.7
                    Layout.fillWidth: true
                }

                Desplazable {
                    id: listaPrincipal
                    espaciado: paginaPrincipal.spacing
                    maximo: completo.espacio - fijosPrincipal.implicitHeight - (recursosPrincipal.visible ? recursosPrincipal.implicitHeight + paginaPrincipal.spacing : 0)
                        - (errorPrincipal.visible ? errorPrincipal.implicitHeight + paginaPrincipal.spacing : 0) - (vacioPrincipal.visible ? vacioPrincipal.implicitHeight + paginaPrincipal.spacing : 0) - paginaPrincipal.spacing
                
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
                                        text: tarjeta.d.etiqueta || tarjeta.modelData
                                        font.weight: Font.DemiBold
                                    }
                                    PlasmaComponents.Label {
                                        text: root.hace(tarjeta.d)
                                        font: Kirigami.Theme.smallFont
                                        opacity: 0.7
                                    }
                                }
                                Item { Layout.fillWidth: true }
                                PlasmaComponents.Button {
                                    readonly property bool cli: (root.cuentas[tarjeta.modelData] || {}).cli !== false
                                    visible: root.vencida(tarjeta.d)
                                    text: cli ? root.t("Iniciar sesión", "Sign in") : root.t("Instalar", "Install")
                                    onClicked: cli ? root.ai("--iniciar-sesion " + root.sh(tarjeta.modelData)) : Qt.openUrlExternally(root.instalar[tarjeta.d.servicio])
                                }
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

                            RowLayout {
                                readonly property var n: tarjeta.d.reinicios
                                readonly property bool claude: (tarjeta.d.servicio || (root.cuentas[tarjeta.modelData] || {}).servicio) === "Claude"
                                readonly property string vence: tarjeta.d.reinicios_vence ? new Date(tarjeta.d.reinicios_vence * 1000).toLocaleDateString(Qt.locale(Qt.locale().uiLanguages[0] || ""), "d MMM") : ""
                                visible: Number.isInteger(n)
                                Layout.fillWidth: true
                                PlasmaComponents.Label {
                                    text: !parent.n ? root.t("Sin reinicios disponibles", "No resets available")
                                        : parent.n + " " + (parent.n === 1 ? root.t("reinicio disponible", "reset available") : root.t("reinicios disponibles", "resets available"))
                                        + (parent.vence ? root.t(", vence el ", ", expires ") + parent.vence : "")
                                    font.pointSize: Kirigami.Theme.smallFont.pointSize
                                    font.features: ({ "tnum": 1 })
                                    Layout.fillWidth: true
                                }
                                PlasmaComponents.Button {
                                    visible: parent.n > 0
                                    text: root.t("Aplicar", "Apply")
                                    onClicked: Qt.openUrlExternally(parent.claude ? "https://claude.ai/settings/usage" : "https://chatgpt.com/codex/settings/usage")
                                }
                            }
                        }
                    }

                    Repeater {
                        model: root.sinSesion
                        RowLayout {
                            id: acceso
                            required property string modelData
                            readonly property var c: root.cuentas[modelData] || {}
                            readonly property bool cli: c.cli === true
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.largeSpacing
                            Logo {
                                servicio: acceso.c.servicio || acceso.modelData
                                opacity: 0.5
                                Layout.preferredWidth: Kirigami.Units.iconSizes.medium
                                Layout.preferredHeight: Kirigami.Units.iconSizes.medium
                            }
                            ColumnLayout {
                                spacing: 0
                                Layout.fillWidth: true
                                PlasmaComponents.Label {
                                    text: acceso.c.etiqueta || acceso.modelData
                                    font.weight: Font.DemiBold
                                }
                                PlasmaComponents.Label {
                                    text: acceso.cli ? root.t("Sin sesión", "Signed out") : root.t("CLI no instalada", "CLI not installed")
                                    font: Kirigami.Theme.smallFont
                                    opacity: 0.7
                                }
                            }
                            PlasmaComponents.Button {
                                text: acceso.cli ? root.t("Iniciar sesión", "Sign in") : root.t("Instalar", "Install")
                                icon.name: acceso.cli ? "go-next-symbolic" : "download-symbolic"
                                onClicked: acceso.cli ? root.ai("--iniciar-sesion " + root.sh(acceso.modelData)) : Qt.openUrlExternally(root.instalar[acceso.c.servicio])
                            }
                        }
                    }
                    RowLayout {
                        visible: Object.keys(root.cuentas).length === 0
                        Layout.fillWidth: true
                        PlasmaComponents.Label { text: root.t("Añadir cuenta", "Add account"); Layout.fillWidth: true }
                        Repeater {
                            model: ["Claude", "Codex"]
                            PlasmaComponents.Button {
                                required property string modelData
                                text: "+ " + modelData
                                onClicked: root.ai("--agregar-cuenta " + root.sh(modelData))
                            }
                        }
                    }

                }
                ColumnLayout {
                    id: fijosPrincipal
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.largeSpacing
                    Fila {
                        visible: root.closeGoDisponible
                        fuente: root.iconos + "closego-symbolic.svg"
                        titulo: "Close & Go"
                        subtitulo: root.t("Sigue trabajando con la tapa cerrada", "Keep working with the lid closed")
                        activo: root.closeGo
                        bloqueado: root.closeGoOcupado
                        onCambiado: valor => root.cambiarCloseGo(valor)
                    }
                    Fila {
                        fuente: root.iconos + "freshstart-symbolic.svg"
                        titulo: "Fresh Start"
                        subtitulo: !root.renovar.activo ? root.t("Arranca tu cuota antes de trabajar", "Start your quota before work")
                            : root.renovar.proximo ? root.t("Próximo: ", "Next: ") + root.cuando(root.renovar.proximo)
                            : root.t("Sin inicios pendientes", "Nothing scheduled")
                        activo: root.renovar.activo === true
                        onCambiado: valor => root.cambiarRenovar({ activo: valor })
                    }
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing
                    id: recursosPrincipal
                    visible: root.visibles.length > 0
                    Kirigami.Separator { Layout.fillWidth: true; opacity: 0.5 }
                    GridLayout {
                        id: recursos
                        Layout.fillWidth: true
                        Layout.topMargin: Kirigami.Units.smallSpacing
                        columns: 1 + root.visibles.length
                        columnSpacing: Kirigami.Units.largeSpacing
                        rowSpacing: Kirigami.Units.smallSpacing
                        readonly property var s: sistema.item
                        readonly property bool cpu: root.visibles.indexOf("cpu") >= 0
                        readonly property bool ram: root.visibles.indexOf("ram") >= 0
                        readonly property bool gpu: root.visibles.indexOf("gpu") >= 0
                        Dato { text: ""; Layout.fillWidth: true }
                        Dato { visible: recursos.cpu; text: "CPU"; opacity: 0.6 }
                        Dato { visible: recursos.ram; text: "RAM"; opacity: 0.6 }
                        Dato { visible: recursos.gpu; text: "GPU"; opacity: 0.6 }
                        Dato { visible: !!recursos.s; text: root.t("Sistema", "System"); opacity: 0.7; Layout.fillWidth: true }
                        Dato { visible: !!recursos.s && recursos.cpu; text: root.porcentaje(recursos.s ? recursos.s.cpu : null) }
                        Dato { visible: !!recursos.s && recursos.ram; text: root.memoria(recursos.s ? recursos.s.usada : null, recursos.s ? recursos.s.total : null) }
                        Dato { visible: !!recursos.s && recursos.gpu; text: root.porcentaje(recursos.s ? recursos.s.usoGpu : null) }
                        Dato { text: "LUSE"; opacity: 0.7; Layout.fillWidth: true }
                        Dato { visible: recursos.cpu; text: root.porcentaje(root.propio.cpu) }
                        Dato { visible: recursos.ram; text: root.bytes(root.propio.ram) }
                        Dato { visible: recursos.gpu; text: root.porcentaje(root.propio.gpu) }
                    }
                }
            }

            Pagina {
                id: paginaInfo
                visible: root.info
                spacing: Kirigami.Units.largeSpacing

                Desplazable {
                    maximo: completo.espacio
                    espaciado: paginaInfo.spacing
                
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.largeSpacing
                        Kirigami.Icon {
                            source: root.iconos + "luse.svg"
                            Layout.preferredWidth: Kirigami.Units.iconSizes.medium
                            Layout.preferredHeight: Kirigami.Units.iconSizes.medium
                        }
                        ColumnLayout {
                            spacing: 0
                            Layout.fillWidth: true
                            PlasmaComponents.Label { text: "LUSE"; font.weight: Font.DemiBold }
                            PlasmaComponents.Label {
                                text: root.t("Versión ", "Version ") + Plasmoid.metaData.version
                                font: Kirigami.Theme.smallFont
                                opacity: 0.7
                            }
                        }
                    }

                    Seccion { text: root.t("Funciones", "Features"); Layout.topMargin: Kirigami.Units.smallSpacing }
                    Repeater {
                        model: [
                            ["Close & Go", root.closeGoDisponible ? "" : root.t("Tu equipo no tiene tapa", "Your computer has no lid"),
                             !root.closeGoDisponible ? root.t("No disponible", "Not available") : root.closeGo ? root.t("Activo", "On") : root.t("Apagado", "Off"), root.closeGo],
                            ["Fresh Start", root.renovar.activo && root.renovar.proximo ? root.t("Próximo: ", "Next: ") + root.cuando(root.renovar.proximo) : "",
                             root.renovar.activo ? root.t("Activo", "On") : root.t("Apagado", "Off"), root.renovar.activo === true],
                            [root.t("Avisos al celular", "Phone alerts"), "", root.avisos.activo ? root.t("Activos", "On") : root.t("Apagados", "Off"), root.avisos.activo === true],
                            [root.t("Comando luse", "luse command"), root.t("Escribe luse en la terminal", "Type luse in the terminal"), root.t("Instalado", "Installed"), true],
                            [root.t("Cuentas activas", "Active accounts"), "",
                             Object.keys(root.cuentas).filter(n => root.cuentas[n].activa !== false).length + root.t(" de ", " of ") + Object.keys(root.cuentas).length, false]
                        ]
                        RowLayout {
                            required property var modelData
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.largeSpacing
                            ColumnLayout {
                                spacing: 0
                                Layout.fillWidth: true
                                PlasmaComponents.Label { text: modelData[0]; Layout.fillWidth: true; elide: Text.ElideRight }
                                PlasmaComponents.Label {
                                    visible: modelData[1] !== ""
                                    text: modelData[1]
                                    font: Kirigami.Theme.smallFont
                                    opacity: 0.7
                                    Layout.fillWidth: true
                                    elide: Text.ElideRight
                                }
                            }
                            PlasmaComponents.Label {
                                text: modelData[2]
                                font: Kirigami.Theme.smallFont
                                color: modelData[3] ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
                                opacity: modelData[3] ? 1 : 0.7
                            }
                        }
                    }

                    Seccion { text: root.t("Registro de errores", "Error log"); Layout.topMargin: Kirigami.Units.smallSpacing }
                    PlasmaComponents.Label {
                        visible: root.errores.length === 0
                        text: root.t("Sin errores registrados", "No errors logged")
                        font: Kirigami.Theme.smallFont
                        opacity: 0.7
                    }
                    Rectangle {
                        visible: root.errores.length > 0
                        Layout.fillWidth: true
                        implicitHeight: Math.min(listaErrores.implicitHeight, Kirigami.Units.gridUnit * 10) + 2
                        radius: Kirigami.Units.cornerRadius
                        color: "transparent"
                        border.color: root.pista
                        PlasmaComponents.ScrollView {
                            id: vistaErrores
                            anchors.fill: parent
                            anchors.margins: 1
                            contentWidth: availableWidth
                            PlasmaComponents.ScrollBar.horizontal.policy: PlasmaComponents.ScrollBar.AlwaysOff
                            contentHeight: listaErrores.implicitHeight
                            ColumnLayout {
                                id: listaErrores
                                width: vistaErrores.availableWidth
                                spacing: 0
                                Repeater {
                                    model: root.errores.slice().reverse()
                                    ColumnLayout {
                                        id: entradaError
                                        required property var modelData
                                        required property int index
                                        Layout.fillWidth: true
                                        spacing: 0
                                        Kirigami.Separator { visible: entradaError.index > 0; Layout.fillWidth: true; opacity: 0.5 }
                                        ColumnLayout {
                                            Layout.fillWidth: true
                                            Layout.margins: Kirigami.Units.smallSpacing * 2
                                            spacing: 2
                                            RowLayout {
                                                Layout.fillWidth: true
                                                PlasmaComponents.Label {
                                                    text: entradaError.modelData.origen + (entradaError.modelData.veces > 1 ? " ×" + entradaError.modelData.veces : "")
                                                    font.pointSize: Kirigami.Theme.smallFont.pointSize
                                                    font.weight: Font.DemiBold
                                                    elide: Text.ElideRight
                                                    Layout.fillWidth: true
                                                }
                                                Dato {
                                                    text: new Date(entradaError.modelData.ts * 1000).toLocaleString(Qt.locale(), "d MMM HH:mm")
                                                    opacity: 0.7
                                                }
                                            }
                                            PlasmaComponents.Label {
                                                text: entradaError.modelData.mensaje
                                                textFormat: Text.PlainText
                                                font: Kirigami.Theme.smallFont
                                                opacity: 0.7
                                                wrapMode: Text.WrapAnywhere
                                                Layout.fillWidth: true
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    RowLayout {
                        visible: root.errores.length > 0
                        Layout.fillWidth: true
                        Item { Layout.fillWidth: true }
                        TextEdit { id: informeErrores; visible: false }
                        PlasmaComponents.Button {
                            text: root.t("Borrar", "Clear")
                            icon.name: "edit-clear-history-symbolic"
                            onClicked: root.ai("--borrar-errores")
                        }
                        PlasmaComponents.Button {
                            id: copiarInforme
                            property bool copiado: false
                            text: copiado ? root.t("Copiado", "Copied") : root.t("Copiar informe", "Copy report")
                            icon.name: "edit-copy-symbolic"
                            onClicked: {
                                informeErrores.text = ["LUSE " + Plasmoid.metaData.version + " · KDE Plasma", ""].concat(root.errores.map(e =>
                                    new Date(e.ts * 1000).toISOString() + " [" + e.origen + "]" + (e.veces > 1 ? " ×" + e.veces : "") + ": " + e.mensaje)).join("\n")
                                informeErrores.selectAll()
                                informeErrores.copy()
                                copiado = true
                                volverCopiar.restart()
                            }
                            Timer { id: volverCopiar; interval: 1500; onTriggered: copiarInforme.copiado = false }
                        }
                    }

                    Seccion { text: root.t("Restablecer", "Reset"); Layout.topMargin: Kirigami.Units.smallSpacing }
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.largeSpacing
                        PlasmaComponents.Label {
                            text: restablecer.confirmar
                                ? root.t("Se cierran todas las sesiones de Claude y Codex de este equipo, se apagan Close & Go y el Fresh Start y todo vuelve a los valores de fábrica.",
                                         "Every Claude and Codex session on this computer is signed out, Close & Go and Fresh Start turn off and everything returns to defaults.")
                                : root.t("Si algo deja de funcionar, vuelve a empezar desde cero.", "If something stops working, start over from scratch.")
                            font: Kirigami.Theme.smallFont
                            opacity: 0.7
                            wrapMode: Text.WordWrap
                            Layout.fillWidth: true
                        }
                        PlasmaComponents.Button {
                            id: restablecer
                            property bool confirmar: false
                            text: confirmar ? root.t("Confirmar", "Confirm") : root.t("Restablecer", "Reset")
                            icon.name: confirmar ? "dialog-warning-symbolic" : "edit-reset-symbolic"
                            onClicked: {
                                if (confirmar) {
                                    confirmar = false
                                    root.restablecer()
                                } else {
                                    confirmar = true
                                    cancelarRestablecer.restart()
                                }
                            }
                            Timer {
                                id: cancelarRestablecer
                                interval: 5000
                                onTriggered: restablecer.confirmar = false
                            }
                        }
                    }

                    Seccion { text: root.t("Créditos", "Credits"); Layout.topMargin: Kirigami.Units.smallSpacing }
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing
                        ColumnLayout {
                            spacing: 0
                            Layout.fillWidth: true
                            PlasmaComponents.Label { text: "Aleff Espinosa Cordova"; font.weight: Font.DemiBold; Layout.fillWidth: true; elide: Text.ElideRight }
                            PlasmaComponents.Label {
                                text: root.t("Creador de LUSE", "Creator of LUSE")
                                font: Kirigami.Theme.smallFont
                                opacity: 0.7
                            }
                        }
                        PlasmaComponents.Button {
                            text: "GitHub"
                            onClicked: Qt.openUrlExternally("https://github.com/aleff-eco")
                        }
                        PlasmaComponents.Button {
                            text: root.t("Portafolio", "Portfolio")
                            onClicked: Qt.openUrlExternally("https://www.devaleff.com/")
                        }
                    }
                }
            }

            Pagina {
                id: paginaAjustes
                visible: root.ajustes
                spacing: Kirigami.Units.largeSpacing

                Segmentado {
                    id: segmentadoAjustes
                    opciones: [root.t("General", "General"), "Fresh Start", root.t("Avisos", "Alerts")]
                    actual: root.pestana
                    implicitWidth: Kirigami.Units.gridUnit * 12
                    ancho: (width - 4) / opciones.length
                    Layout.fillWidth: true
                    onElegido: i => Plasmoid.configuration.pestana = i
                }
                Desplazable {
                    id: desplazableAjustes
                    espaciado: paginaAjustes.spacing
                    maximo: completo.espacio - segmentadoAjustes.implicitHeight - paginaAjustes.spacing
                
                    ColumnLayout {
                        visible: root.pestana === 0
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.largeSpacing
                        Seccion { text: root.t("Cuentas", "Accounts") }
                        PlasmaComponents.Label {
                            visible: root.errorSesion !== ""
                            text: root.errorSesion
                            textFormat: Text.PlainText
                            color: Kirigami.Theme.negativeTextColor
                            wrapMode: Text.WordWrap
                            Layout.fillWidth: true
                        }
                        Repeater {
                            id: repetidorCuentas
                            model: Object.keys(root.cuentas)
                            ColumnLayout {
                                id: filaCuenta
                                required property string modelData
                                required property int index
                                readonly property var c: root.cuentas[modelData] || {}
                                readonly property int total: Object.keys(root.cuentas).length
                                readonly property bool usable: c.sesion === true && !c.predeterminada
                                property bool editando: false
                                property bool confirmar: false
                                Layout.fillWidth: true
                                spacing: Kirigami.Units.smallSpacing

                                readonly property bool lineaArriba: root.origenArrastre >= 0 && root.destinoArrastre === index && index !== root.origenArrastre && index !== root.origenArrastre + 1
                                readonly property bool lineaAbajo: root.origenArrastre >= 0 && root.destinoArrastre === total && index === total - 1 && index !== root.origenArrastre
                                opacity: root.origenArrastre === index ? 0.5 : 1

                                function mover(paso) {
                                    const ids = Object.keys(root.cuentas)
                                    ids.splice(index + paso, 0, ids.splice(index, 1)[0])
                                    root.ai("--ordenar-cuentas " + root.json(ids))
                                }
                                function renombrar(texto) {
                                    editando = false
                                    root.editarCuenta(modelData, { alias: texto })
                                }

                                Rectangle {
                                    Layout.fillWidth: true
                                    implicitHeight: 2
                                    color: filaCuenta.lineaArriba ? Kirigami.Theme.highlightColor : "transparent"
                                }
                                RowLayout {
                                    Layout.fillWidth: true
                                    spacing: Kirigami.Units.largeSpacing
                                    Kirigami.Icon {
                                        source: "drag-handle-symbolic"
                                        implicitWidth: Kirigami.Units.iconSizes.small
                                        implicitHeight: implicitWidth
                                        opacity: asa.containsMouse || activeFocus ? 1 : 0.5
                                        activeFocusOnTab: true
                                        Accessible.role: Accessible.Button
                                        Accessible.name: root.t("Arrastrar para ordenar", "Drag to reorder")
                                        Keys.onUpPressed: if (filaCuenta.index > 0) filaCuenta.mover(-1)
                                        Keys.onDownPressed: if (filaCuenta.index < filaCuenta.total - 1) filaCuenta.mover(1)
                                        MouseArea {
                                            id: asa
                                            anchors.fill: parent
                                            anchors.margins: -Kirigami.Units.smallSpacing
                                            hoverEnabled: true
                                            preventStealing: true
                                            cursorShape: pressed ? Qt.ClosedHandCursor : Qt.OpenHandCursor
                                            onPressed: {
                                                root.origenArrastre = filaCuenta.index
                                                root.destinoArrastre = filaCuenta.index
                                            }
                                            onPositionChanged: mouse => {
                                                if (!pressed) return
                                                const vista = desplazableAjustes.contentItem
                                                const yVista = mapToItem(desplazableAjustes, mouse.x, mouse.y).y
                                                const paso = yVista < Kirigami.Units.gridUnit ? -8 : yVista > desplazableAjustes.height - Kirigami.Units.gridUnit ? 8 : 0
                                                if (paso) vista.contentY = Math.max(0, Math.min(vista.contentHeight - vista.height, vista.contentY + paso))
                                                const y = mapToItem(filaCuenta.parent, mouse.x, mouse.y).y
                                                let destino = 0
                                                for (let i = 0; i < repetidorCuentas.count; i++) {
                                                    const fila = repetidorCuentas.itemAt(i)
                                                    if (y > fila.y + fila.height / 2) destino = i + 1
                                                }
                                                root.destinoArrastre = destino
                                            }
                                            onReleased: {
                                                const destino = root.destinoArrastre > root.origenArrastre ? root.destinoArrastre - 1 : root.destinoArrastre
                                                const paso = destino - root.origenArrastre
                                                root.origenArrastre = -1
                                                if (paso !== 0) filaCuenta.mover(paso)
                                            }
                                            onCanceled: root.origenArrastre = -1
                                        }
                                    }
                                    Rectangle {
                                        implicitWidth: Kirigami.Units.iconSizes.medium
                                        implicitHeight: implicitWidth
                                        radius: width / 2
                                        color: Qt.rgba(Kirigami.Theme.highlightColor.r, Kirigami.Theme.highlightColor.g, Kirigami.Theme.highlightColor.b, 0.22)
                                        opacity: filaCuenta.c.activa === false ? 0.5 : 1
                                        PlasmaComponents.Label {
                                            anchors.centerIn: parent
                                            text: filaCuenta.c.iniciales || ""
                                            font.weight: Font.DemiBold
                                            font.pointSize: Kirigami.Theme.smallFont.pointSize
                                        }
                                    }
                                    ColumnLayout {
                                        spacing: 0
                                        Layout.fillWidth: true
                                        PlasmaComponents.Label {
                                            visible: !filaCuenta.editando
                                            text: filaCuenta.c.nombre || filaCuenta.modelData
                                            elide: Text.ElideRight
                                            Layout.fillWidth: true
                                        }
                                        PlasmaComponents.TextField {
                                            visible: filaCuenta.editando
                                            Layout.fillWidth: true
                                            placeholderText: filaCuenta.c.original || ""
                                            maximumLength: 24
                                            onVisibleChanged: if (visible) { text = filaCuenta.c.alias || ""; forceActiveFocus(); selectAll() }
                                            onAccepted: filaCuenta.renombrar(text)
                                            onActiveFocusChanged: if (!activeFocus && filaCuenta.editando) filaCuenta.renombrar(text)
                                            Keys.onEscapePressed: filaCuenta.editando = false
                                        }
                                        RowLayout {
                                            spacing: Kirigami.Units.smallSpacing
                                            PlasmaComponents.Label {
                                                text: [filaCuenta.c.servicio, filaCuenta.c.sesion ? filaCuenta.c.plan : root.t("Sin sesión", "Signed out")].filter(Boolean).join(" · ")
                                                font: Kirigami.Theme.smallFont
                                                opacity: 0.7
                                            }
                                            Kirigami.Icon {
                                                visible: filaCuenta.c.barra === false
                                                source: "view-hidden-symbolic"
                                                implicitWidth: Kirigami.Units.iconSizes.small
                                                implicitHeight: implicitWidth
                                                opacity: 0.7
                                            }
                                        }
                                    }
                                    PlasmaComponents.Switch {
                                        checked: filaCuenta.c.activa !== false
                                        enabled: !checked || Object.keys(root.cuentas).filter(n => root.cuentas[n].activa !== false).length > 1
                                        onToggled: {
                                            const cambios = {}
                                            cambios[filaCuenta.modelData] = checked
                                            root.ai("--activar-cuentas " + root.json(cambios))
                                        }
                                    }
                                    PlasmaComponents.ToolButton {
                                        id: masOpciones
                                        icon.name: "overflow-menu"
                                        Accessible.name: root.t("Más opciones", "More options")
                                        PlasmaComponents.ToolTip { text: root.t("Más opciones", "More options") }
                                        onClicked: menuCuenta.popup(masOpciones, 0, masOpciones.height)
                                        PlasmaComponents.Menu {
                                            id: menuCuenta
                                            PlasmaComponents.MenuItem {
                                                text: root.t("Cambiar nombre", "Rename")
                                                icon.name: "edit-rename"
                                                onTriggered: filaCuenta.editando = true
                                            }
                                            PlasmaComponents.MenuItem {
                                                text: filaCuenta.c.barra === false ? root.t("Mostrar en la barra", "Show in panel") : root.t("Ocultar de la barra", "Hide from panel")
                                                icon.name: filaCuenta.c.barra === false ? "view-visible" : "view-hidden"
                                                onTriggered: root.editarCuenta(filaCuenta.modelData, { barra: filaCuenta.c.barra === false })
                                            }
                                            PlasmaComponents.MenuSeparator {}
                                            PlasmaComponents.MenuItem {
                                                visible: !filaCuenta.c.sesion
                                                height: visible ? implicitHeight : 0
                                                text: root.t("Iniciar sesión", "Sign in")
                                                icon.name: "user-identity"
                                                onTriggered: root.ai("--iniciar-sesion " + root.sh(filaCuenta.modelData))
                                            }
                                            PlasmaComponents.MenuItem {
                                                visible: filaCuenta.c.sesion === true
                                                height: visible ? implicitHeight : 0
                                                text: root.t("Abrir en terminal", "Open in terminal")
                                                icon.name: "utilities-terminal"
                                                onTriggered: root.ai("--abrir-terminal " + root.sh(filaCuenta.modelData))
                                            }
                                            PlasmaComponents.MenuItem {
                                                visible: filaCuenta.usable
                                                height: visible ? implicitHeight : 0
                                                text: root.t("Usar en este equipo", "Use on this computer")
                                                icon.name: "computer"
                                                onTriggered: root.ai("--usar-cuenta " + root.sh(filaCuenta.modelData))
                                            }
                                            PlasmaComponents.MenuItem {
                                                text: root.t("Cerrar sesión y quitar", "Sign out and remove")
                                                icon.name: "system-log-out"
                                                onTriggered: filaCuenta.confirmar = true
                                            }
                                        }
                                    }
                                }
                                Rectangle {
                                    visible: filaCuenta.lineaAbajo
                                    Layout.fillWidth: true
                                    implicitHeight: 2
                                    color: Kirigami.Theme.highlightColor
                                }
                                RowLayout {
                                    visible: filaCuenta.confirmar
                                    Layout.fillWidth: true
                                    Layout.leftMargin: Kirigami.Units.iconSizes.small + Kirigami.Units.iconSizes.medium + Kirigami.Units.largeSpacing * 2
                                    PlasmaComponents.Label {
                                        text: root.t("¿Cerrar sesión y quitar la cuenta?", "Sign out and remove this account?")
                                        font: Kirigami.Theme.smallFont
                                        wrapMode: Text.WordWrap
                                        Layout.fillWidth: true
                                    }
                                    PlasmaComponents.ToolButton {
                                        text: root.t("Cancelar", "Cancel")
                                        onClicked: filaCuenta.confirmar = false
                                    }
                                    PlasmaComponents.ToolButton {
                                        text: root.t("Quitar", "Remove")
                                        onClicked: {
                                            filaCuenta.confirmar = false
                                            root.ai("--eliminar-cuenta " + root.sh(filaCuenta.modelData))
                                        }
                                    }
                                }
                            }
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            PlasmaComponents.Label { text: root.t("Añadir cuenta", "Add account"); Layout.fillWidth: true }
                            Repeater {
                                model: ["Claude", "Codex"]
                                PlasmaComponents.Button {
                                    required property string modelData
                                    text: "+ " + modelData
                                    onClicked: root.ai("--agregar-cuenta " + root.sh(modelData))
                                }
                            }
                        }

                        Seccion {
                            text: root.t("Apariencia", "Appearance")
                            Layout.topMargin: Kirigami.Units.largeSpacing
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            PlasmaComponents.Label { text: root.t("Mostrar", "Show"); Layout.fillWidth: true }
                            Segmentado {
                                opciones: [root.t("Usado", "Used"), root.t("Libre", "Left")]
                                actual: root.libre ? 1 : 0
                                onElegido: i => Plasmoid.configuration.libre = i === 1
                            }
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            PlasmaComponents.Label { text: root.t("Panel", "Panel"); Layout.fillWidth: true }
                            Segmentado {
                                opciones: [root.t("Número", "Number"), root.t("Círculo", "Ring")]
                                actual: root.circulo ? 1 : 0
                                onElegido: i => Plasmoid.configuration.circulo = i === 1
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            PlasmaComponents.Label { text: root.t("Recursos", "Resources"); Layout.fillWidth: true }
                            Repeater {
                                model: root.metricas
                                Chip {
                                    required property var modelData
                                    texto: modelData[1]
                                    elegido: modelData[2]
                                    onPulsado: Plasmoid.configuration[{ cpu: "verCpu", ram: "verRam", gpu: "verGpu" }[modelData[0]]] = !elegido
                                }
                            }
                        }

                    }
                    ColumnLayout {
                        visible: root.pestana === 1
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.largeSpacing
                        Fila {
                            fuente: root.iconos + "freshstart-symbolic.svg"
                            titulo: "Fresh Start"
                            subtitulo: !root.renovar.activo ? root.t("Arranca tu cuota antes de trabajar", "Start your quota before work")
                                : root.renovar.proximo ? root.t("Próximo: ", "Next: ") + root.cuando(root.renovar.proximo)
                                : root.t("Sin inicios pendientes", "Nothing scheduled")
                            activo: root.renovar.activo === true
                            onCambiado: valor => root.cambiarRenovar({ activo: valor })
                        }
                        PlasmaComponents.Label {
                            text: root.t("Envía un mensaje mínimo al empezar cada ventana para que tu cuota se reinicie antes.",
                                         "Sends a tiny message when each window opens so your quota resets sooner.")
                            font: Kirigami.Theme.smallFont
                            opacity: 0.7
                            wrapMode: Text.WordWrap
                            Layout.fillWidth: true
                        }
                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.smallSpacing
                            PlasmaComponents.Label { text: root.t("Cuentas", "Accounts") }
                            Rectangle {
                                readonly property real fila: Kirigami.Units.gridUnit * 1.6
                                Layout.fillWidth: true
                                implicitHeight: Math.min(Math.max(flujoCuentas.implicitHeight, fila), fila * 3.5 + Kirigami.Units.smallSpacing * 3) + Kirigami.Units.smallSpacing * 2
                                radius: Kirigami.Units.cornerRadius
                                color: "transparent"
                                border.color: root.pista
                                PlasmaComponents.ScrollView {
                                    id: selectorCuentas
                                    anchors.fill: parent
                                    anchors.margins: Kirigami.Units.smallSpacing
                                    contentWidth: availableWidth
                                    PlasmaComponents.ScrollBar.horizontal.policy: PlasmaComponents.ScrollBar.AlwaysOff
                                    contentHeight: flujoCuentas.implicitHeight
                                    Flow {
                                        id: flujoCuentas
                                        width: selectorCuentas.availableWidth
                                        spacing: Kirigami.Units.smallSpacing
                                        Repeater {
                                            model: root.renovar.disponibles || []
                                            Chip {
                                                required property string modelData
                                                texto: (root.renovar.etiquetas || {})[modelData] || modelData
                                                anchoMaximo: flujoCuentas.width
                                                elegido: (root.renovar.cuentas || {})[modelData] === true
                                                onPulsado: {
                                                    const cuentas = Object.assign({}, root.renovar.cuentas)
                                                    cuentas[modelData] = !elegido
                                                    root.cambiarRenovar({ cuentas: cuentas })
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            readonly property int desde: root.renovar.desde !== undefined ? root.renovar.desde : 6
                            readonly property int hasta: root.renovar.hasta !== undefined ? root.renovar.hasta : 24
                            PlasmaComponents.Label { text: root.t("Desde", "From"); Layout.fillWidth: true }
                            PlasmaComponents.ComboBox {
                                model: Array.from({ length: 24 }, (_, h) => root.hora(h))
                                currentIndex: parent.desde
                                onActivated: i => root.cambiarRenovar({ desde: i, hasta: Math.max(parent.hasta, i + 1) })
                            }
                            PlasmaComponents.Label { text: root.t("hasta", "until") }
                            PlasmaComponents.ComboBox {
                                readonly property var opciones: [{ texto: root.t("Todo el día", "All day"), valor: 24 }]
                                    .concat(Array.from({ length: 23 - parent.desde }, (_, i) => ({ texto: root.hora(parent.desde + i + 1), valor: parent.desde + i + 1 })))
                                model: opciones
                                textRole: "texto"
                                currentIndex: parent.hasta >= 24 ? 0 : parent.hasta - parent.desde
                                onActivated: i => root.cambiarRenovar({ hasta: opciones[i].valor })
                            }
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            PlasmaComponents.Label { text: root.t("Días", "Days"); Layout.fillWidth: true }
                            Repeater {
                                model: root.es ? ["L", "M", "X", "J", "V", "S", "D"] : ["M", "T", "W", "T", "F", "S", "S"]
                                Chip {
                                    required property int index
                                    required property string modelData
                                    texto: modelData
                                    elegido: (root.renovar.dias || []).indexOf(index) >= 0
                                    onPulsado: {
                                        const dias = (root.renovar.dias || []).filter(d => d !== index)
                                        if (!elegido) dias.push(index)
                                        root.cambiarRenovar({ dias: dias.sort() })
                                    }
                                }
                            }
                        }
                        PlasmaComponents.Label {
                            visible: (root.renovar.vista || []).length > 0
                            text: root.t("Ventanas: ", "Windows: ") + (root.renovar.vista || []).map(v => root.horaDe(v[0]) + "–" + root.horaDe(v[1])).join(" · ")
                            font.pointSize: Kirigami.Theme.smallFont.pointSize
                            font.features: ({ "tnum": 1 })
                            opacity: 0.7
                            wrapMode: Text.WordWrap
                            Layout.fillWidth: true
                        }
                        PlasmaComponents.Label {
                            readonly property var e: (root.renovar.historial || []).slice(-1)[0]
                            visible: !!e
                            textFormat: Text.PlainText
                            text: !e ? "" : (e.ok ? "✓ " : "✗ ") + e.cuenta + " · " + root.cuando(e.ts)
                                + (e.ok && e.tokens ? " · " + e.tokens + " tokens" : "") + (!e.ok && e.error ? " · " + e.error : "")
                            font: Kirigami.Theme.smallFont
                            opacity: 0.7
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                    }
                    ColumnLayout {
                        visible: root.pestana === 2
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.largeSpacing
                        Fila {
                            fuente: "notifications-symbolic"
                            titulo: root.t("Avisos al celular", "Phone alerts")
                            subtitulo: root.t("Con la app gratuita ntfy", "With the free ntfy app")
                            activo: root.avisos.activo === true
                            onCambiado: valor => root.cambiarAvisos({ activo: valor })
                        }
                        ColumnLayout {
                            visible: root.avisos.activo === true && !!root.avisos.tema
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.smallSpacing
                            RowLayout {
                                Layout.fillWidth: true
                                PlasmaComponents.Label { text: root.t("Tema", "Topic") }
                                TextEdit {
                                    id: tema
                                    text: root.avisos.tema || ""
                                    readOnly: true
                                    selectByMouse: true
                                    color: root.texto
                                    font.family: "monospace"
                                    font.pointSize: Kirigami.Theme.smallFont.pointSize
                                    horizontalAlignment: Text.AlignRight
                                    Layout.fillWidth: true
                                }
                                PlasmaComponents.ToolButton {
                                    id: copiarTema
                                    icon.name: "edit-copy-symbolic"
                                    display: PlasmaComponents.AbstractButton.IconOnly
                                    text: root.t("Copiar", "Copy")
                                    onClicked: { tema.selectAll(); tema.copy(); tema.deselect(); root.prueba = root.t("Copiado", "Copied"); limpiarPrueba.restart() }
                                    PlasmaComponents.ToolTip { text: copiarTema.text }
                                }
                                PlasmaComponents.ToolButton {
                                    id: verQr
                                    visible: (root.avisos.qr || []).length > 0
                                    checkable: true
                                    icon.name: "view-barcode-qr-symbolic"
                                    display: PlasmaComponents.AbstractButton.IconOnly
                                    text: root.t("Mostrar QR", "Show QR")
                                    PlasmaComponents.ToolTip { text: verQr.text }
                                }
                                PlasmaComponents.Button {
                                    text: root.t("Probar", "Test")
                                    onClicked: root.ai("--avisos-probar")
                                }
                            }
                            Rectangle {
                                readonly property var filas: root.avisos.qr || []
                                visible: verQr.checked && filas.length > 0
                                Layout.alignment: Qt.AlignHCenter
                                Layout.preferredWidth: Kirigami.Units.gridUnit * 8
                                Layout.preferredHeight: Layout.preferredWidth
                                radius: Kirigami.Units.cornerRadius
                                color: "white"
                                Canvas {
                                    anchors.fill: parent
                                    property var filas: parent.filas
                                    onFilasChanged: requestPaint()
                                    onWidthChanged: requestPaint()
                                    onVisibleChanged: requestPaint()
                                    onPaint: {
                                        const ctx = getContext("2d")
                                        ctx.reset()
                                        const lado = filas.length + 4, celda = width / lado
                                        ctx.fillStyle = "black"
                                        for (let y = 0; y < filas.length; y++)
                                            for (let x = 0; x < filas[y].length; x++)
                                                if (filas[y][x] === "1")
                                                    ctx.fillRect(Math.floor((x + 2) * celda), Math.floor((y + 2) * celda), Math.ceil(celda), Math.ceil(celda))
                                    }
                                }
                            }
                            PlasmaComponents.Label {
                                text: root.prueba || (verQr.checked ? root.t("Escanéalo para ver el tema en el celular. Luego, en la app ntfy, toca + y suscríbete a ese tema.", "Scan to view the topic on your phone. Then, in ntfy, tap + and subscribe to that topic.")
                                    : root.t("Instala ntfy para recibir avisos en tu celular.", "Install ntfy to receive alerts on your phone."))
                                font: Kirigami.Theme.smallFont
                                opacity: 0.7
                                wrapMode: Text.WordWrap
                                Layout.fillWidth: true
                            }
                            RowLayout {
                                Layout.fillWidth: true
                                PlasmaComponents.Label { text: root.t("Avisar al", "Alert at"); Layout.fillWidth: true }
                                Repeater {
                                    model: [75, 80, 90, 95, 100]
                                    Chip {
                                        required property int modelData
                                        texto: modelData
                                        elegido: (root.avisos.umbrales || []).indexOf(modelData) >= 0
                                        onPulsado: {
                                            const umbrales = (root.avisos.umbrales || []).filter(u => u !== modelData)
                                            if (!elegido) umbrales.push(modelData)
                                            root.cambiarAvisos({ umbrales: umbrales.sort((a, b) => a - b) })
                                        }
                                    }
                                }
                            }
                            PlasmaComponents.Label { text: root.t("Avisar de", "Alert me about") }
                            Flow {
                                Layout.fillWidth: true
                                spacing: Kirigami.Units.smallSpacing
                                Repeater {
                                    model: [["estado", root.t("Cambios", "Changes")], ["fresh", root.t("Inicios", "Starts")],
                                            ["fallo", root.t("Fallos", "Failures")], ["uso", root.t("Uso", "Usage")],
                                            ["listo", root.t("Listo", "Ready")], ["sesion", root.t("Sesión", "Session")]]
                                    Chip {
                                        required property var modelData
                                        texto: modelData[1]
                                        elegido: (root.avisos.eventos || {})[modelData[0]] !== false
                                        onPulsado: {
                                            const eventos = {}
                                            eventos[modelData[0]] = !elegido
                                            root.cambiarAvisos({ eventos: Object.assign({}, root.avisos.eventos, eventos) })
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
