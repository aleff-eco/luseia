import Cairo from 'cairo';
import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import GObject from 'gi://GObject';
import Pango from 'gi://Pango';
import St from 'gi://St';

import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Config from 'resource:///org/gnome/shell/misc/config.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';
import * as PopupMenu from 'resource:///org/gnome/shell/ui/popupMenu.js';

const REFRESH_SECONDS = 180;
const CLOCK_SECONDS = 30;
const PANEL_LOGO_SIZE = 16;
const PANEL_RING_SIZE = 20;
const MENU_INDICATOR_SIZE = 32;
const STALE_OPACITY = 128;
const BAR_DURATION = 200;
const TONE_CLASSES = ['luse-accent', 'luse-warning', 'luse-critical'];
const UMBRALES = [75, 80, 90, 95, 100];
const EVENTOS = ['estado', 'fresh', 'fallo', 'uso', 'listo', 'sesion'];
const icono = name => new Gio.FileIcon({
    file: Gio.File.new_for_path(GLib.build_filenamev([GLib.get_user_data_dir(), 'luse', 'iconos', `${name}.svg`])),
});
const TEXTOS = {
    es: {
        cabecera: 'LUSE',
        ahora: 'Ahora',
        haceMinutos: minutes => `Hace ${minutes} min`,
        sinConexion: 'Sin conexión',
        sinDatos: 'Sin datos',
        sesionVencida: 'Sesión vencida',
        sesion: 'Sesión',
        semana: 'Semana',
        usado: 'usado',
        libre: 'libre',
        usadoTitulo: 'Usado',
        libreTitulo: 'Libre',
        numero: 'Número',
        circulo: 'Círculo',
        closeGo: 'Close & Go',
        closeGoDescripcion: 'Sigue trabajando con la tapa cerrada',
        actualizar: 'Actualizar ahora',
        iniciarSesion: 'Inicia sesión en Claude Code o Codex para ver tu uso',
        activarCloseGo: 'Activar Close & Go',
        desactivarCloseGo: 'Desactivar Close & Go',
        procesoTermino: (process, status) => `${process} terminó con ${status}`,
        estadoDesconocido: state => `estado desconocido: ${state || 'vacío'}`,
        dia: 'd',
        hora: 'h',
        minuto: 'min',
        configuracion: 'Configuración',
        volver: 'Volver',
        apariencia: 'Apariencia',
        servicios: 'Servicios',
        avisos: 'Avisos',
        avisosTitulo: 'Avisos al celular',
        avisosResumen: 'Con la app gratuita ntfy',
        tema: 'Tema',
        copiar: 'Copiar',
        copiado: 'Copiado',
        probar: 'Probar',
        enviado: 'Enviado',
        noEnviado: 'No se pudo enviar',
        avisosAyuda: 'Instala ntfy para recibir avisos en tu celular.',
        avisosQr: 'Escanéalo para ver el tema en el celular. Luego, en la app ntfy, toca + y suscríbete a ese tema.',
        avisarAl: 'Avisar al',
        avisarDe: 'Avisar de',
        general: 'General',
        eventos: {estado: 'Cambios', fresh: 'Inicios', fallo: 'Fallos', uso: 'Uso', listo: 'Listo', sesion: 'Sesión'},
        mostrar: 'Mostrar',
        panel: 'Panel',
        autoInicio: 'Fresh Start',
        autoInicioResumen: 'Arranca tu cuota antes de trabajar',
        autoInicioExplicacion: 'Envía un mensaje mínimo al empezar cada ventana para que tu cuota se reinicie antes.',
        activarAutoInicio: 'Activar Fresh Start',
        desactivarAutoInicio: 'Desactivar Fresh Start',
        proximo: cuando => `Próximo: ${cuando}`,
        sinPendientes: 'Sin inicios pendientes',
        cuentas: 'Cuentas',
        desde: 'Desde',
        hasta: 'Hasta',
        todoElDia: 'Todo el día',
        dias: 'Días',
        letrasDias: ['L', 'M', 'X', 'J', 'V', 'S', 'D'],
        ventanas: 'Ventanas',
        hoy: 'hoy',
        manana: 'mañana',
        sistema: 'Sistema',
        recursos: 'Recursos',
        restablecer: 'Restablecer',
        confirmar: 'Confirmar',
        arrastrar: 'Arrastrar para ordenar',
        mostrarBarra: 'Mostrar en la barra',
        ocultarBarra: 'Ocultar de la barra',
        renombrar: 'Cambiar nombre',
        usarEquipo: 'Usar en este equipo',
        abrirTerminal: 'Abrir en terminal',
        reinicio: 'reinicio disponible',
        reinicios: 'reinicios disponibles',
        sinReinicios: 'Sin reinicios disponibles',
        aplicarReinicio: 'Aplicar',
        vence: fecha => `, vence el ${fecha}`,
        idioma: 'es',
        quitar: 'Cerrar sesión y quitar',
        quitarPregunta: '¿Cerrar sesión y quitar la cuenta?',
        quitarBoton: 'Quitar',
        cancelar: 'Cancelar',
        masOpciones: 'Más opciones',
        cuentasTitulo: 'Cuentas',
        anadirCuenta: 'Añadir cuenta',
        sinSesion: 'Sin sesión',
        cliNoInstalada: 'CLI no instalada',
        iniciarSesionBoton: 'Iniciar sesión',
        instalar: 'Instalar',
        restablecerAyuda: 'Si algo deja de funcionar, vuelve a empezar desde cero.',
        restablecerAviso: 'Se cierran todas las sesiones de Claude y Codex de este equipo, se apagan Close & Go y el Fresh Start y todo vuelve a los valores de fábrica.',
        restar: 'Restar una hora',
        sumar: 'Sumar una hora',
        informacion: 'Información',
        version: v => `Versión ${v}`,
        funciones: 'Funciones',
        activo: 'Activo',
        apagado: 'Apagado',
        activos: 'Activos',
        apagados: 'Apagados',
        noDisponible: 'No disponible',
        sinTapa: 'Tu equipo no tiene tapa',
        avisosCelular: 'Avisos al celular',
        comandoLuse: 'Comando luse',
        instalado: 'Instalado',
        escribeLuse: 'Escribe luse en la terminal',
        cuentasActivas: 'Cuentas activas',
        deTotal: (a, t) => `${a} de ${t}`,
        creditos: 'Créditos',
        creador: 'Creador de LUSE',
        portafolio: 'Portafolio',
        registro: 'Registro de errores',
        sinErrores: 'Sin errores registrados',
        borrar: 'Borrar',
        copiarInforme: 'Copiar informe',
        informacionErrores: 'Información: hay errores nuevos',
    },
    en: {
        cabecera: 'LUSE',
        ahora: 'Now',
        haceMinutos: minutes => `${minutes} min ago`,
        sinConexion: 'Offline',
        sinDatos: 'No data',
        sesionVencida: 'Session expired',
        sesion: 'Session',
        semana: 'Week',
        usado: 'used',
        libre: 'left',
        usadoTitulo: 'Used',
        libreTitulo: 'Left',
        numero: 'Number',
        circulo: 'Ring',
        closeGo: 'Close & Go',
        closeGoDescripcion: 'Keep working with the lid closed',
        actualizar: 'Refresh now',
        iniciarSesion: 'Sign in to Claude Code or Codex to see your usage',
        activarCloseGo: 'Enable Close & Go',
        desactivarCloseGo: 'Disable Close & Go',
        procesoTermino: (process, status) => `${process} exited with ${status}`,
        estadoDesconocido: state => `unknown state: ${state || 'empty'}`,
        dia: 'd',
        hora: 'h',
        minuto: 'min',
        configuracion: 'Settings',
        volver: 'Back',
        apariencia: 'Appearance',
        servicios: 'Services',
        avisos: 'Alerts',
        avisosTitulo: 'Phone alerts',
        avisosResumen: 'With the free ntfy app',
        tema: 'Topic',
        copiar: 'Copy',
        copiado: 'Copied',
        probar: 'Test',
        enviado: 'Sent',
        noEnviado: 'Could not send',
        avisosAyuda: 'Install ntfy to receive alerts on your phone.',
        avisosQr: 'Scan to view the topic on your phone. Then, in ntfy, tap + and subscribe to that topic.',
        avisarAl: 'Alert at',
        avisarDe: 'Alert me about',
        general: 'General',
        eventos: {estado: 'Changes', fresh: 'Starts', fallo: 'Failures', uso: 'Usage', listo: 'Ready', sesion: 'Session'},
        mostrar: 'Show',
        panel: 'Panel',
        autoInicio: 'Fresh Start',
        autoInicioResumen: 'Start your quota before work',
        autoInicioExplicacion: 'Sends a tiny message when each window opens so your quota resets sooner.',
        activarAutoInicio: 'Enable Fresh Start',
        desactivarAutoInicio: 'Disable Fresh Start',
        proximo: cuando => `Next: ${cuando}`,
        sinPendientes: 'Nothing scheduled',
        cuentas: 'Accounts',
        desde: 'From',
        hasta: 'Until',
        todoElDia: 'All day',
        dias: 'Days',
        letrasDias: ['M', 'T', 'W', 'T', 'F', 'S', 'S'],
        ventanas: 'Windows',
        hoy: 'today',
        manana: 'tomorrow',
        sistema: 'System',
        recursos: 'Resources',
        restablecer: 'Reset',
        confirmar: 'Confirm',
        arrastrar: 'Drag to reorder',
        mostrarBarra: 'Show in panel',
        ocultarBarra: 'Hide from panel',
        renombrar: 'Rename',
        usarEquipo: 'Use on this computer',
        abrirTerminal: 'Open in terminal',
        reinicio: 'reset available',
        reinicios: 'resets available',
        sinReinicios: 'No resets available',
        aplicarReinicio: 'Apply',
        vence: fecha => `, expires ${fecha}`,
        idioma: 'en',
        quitar: 'Sign out and remove',
        quitarPregunta: 'Sign out and remove this account?',
        quitarBoton: 'Remove',
        cancelar: 'Cancel',
        masOpciones: 'More options',
        cuentasTitulo: 'Accounts',
        anadirCuenta: 'Add account',
        sinSesion: 'Signed out',
        cliNoInstalada: 'CLI not installed',
        iniciarSesionBoton: 'Sign in',
        instalar: 'Install',
        restablecerAyuda: 'If something stops working, start over from scratch.',
        restablecerAviso: 'Every Claude and Codex session on this computer is signed out, Close & Go and Fresh Start turn off and everything returns to defaults.',
        restar: 'One hour earlier',
        sumar: 'One hour later',
        informacion: 'About',
        version: v => `Version ${v}`,
        funciones: 'Features',
        activo: 'On',
        apagado: 'Off',
        activos: 'On',
        apagados: 'Off',
        noDisponible: 'Not available',
        sinTapa: 'Your computer has no lid',
        avisosCelular: 'Phone alerts',
        comandoLuse: 'luse command',
        instalado: 'Installed',
        escribeLuse: 'Type luse in the terminal',
        cuentasActivas: 'Active accounts',
        deTotal: (a, t) => `${a} of ${t}`,
        creditos: 'Credits',
        creador: 'Creator of LUSE',
        portafolio: 'Portfolio',
        registro: 'Error log',
        sinErrores: 'No errors logged',
        borrar: 'Clear',
        copiarInforme: 'Copy report',
        informacionErrores: 'About: new errors',
    },
};
const T = TEXTOS[GLib.get_language_names()[0]?.startsWith('es') ? 'es' : 'en'];
const INSTALAR = {
    Claude: 'https://docs.anthropic.com/en/docs/claude-code/setup',
    Codex: 'https://github.com/openai/codex',
};
const REINICIOS = {
    Claude: 'https://claude.ai/settings/usage',
    Codex: 'https://chatgpt.com/codex/settings/usage',
};
const LIMITS = [
    [T.sesion, 'sesion', 'reinicio'],
    [T.semana, 'semana', 'reinicio_semana'],
];

function textoReinicios(n, vence) {
    if (!n)
        return T.sinReinicios;
    const fecha = vence ? T.vence(new Date(vence * 1000).toLocaleDateString(T.idioma, {day: 'numeric', month: 'short'})) : '';
    return `${n} ${n === 1 ? T.reinicio : T.reinicios}${fecha}`;
}

function formatPercent(value) {
    if (typeof value !== 'number' || !Number.isFinite(value))
        return '–';
    return `${Math.round(value)}%`;
}

function displayValue(value, showFree) {
    if (typeof value !== 'number' || !Number.isFinite(value))
        return null;
    const bounded = Math.max(0, Math.min(100, value));
    return showFree ? 100 - bounded : bounded;
}

function sessionExpired(usage) {
    return (usage.codigo === 401 || usage.codigo === 403) &&
        !(usage.actualizado > (usage.fallo ?? 0));
}

function formatAge(updated, stale, now) {
    if (stale === true)
        return T.sinConexion;
    if (typeof updated !== 'number' || !Number.isFinite(updated))
        return T.sinDatos;
    const minutes = Math.max(0, Math.round((now - updated) / 60));
    return minutes < 1 ? T.ahora : T.haceMinutos(minutes);
}

function formatRemaining(reset, now) {
    if (typeof reset !== 'number' || !Number.isFinite(reset))
        return '';

    const remainingMinutes = Math.max(0, Math.round((reset - now) / 60));
    const days = Math.floor(remainingMinutes / 1440);
    const hours = Math.floor(remainingMinutes % 1440 / 60);
    const minutes = remainingMinutes % 60;
    let relative;
    if (days > 0)
        relative = `${days} ${T.dia} ${hours} ${T.hora}`;
    else if (hours > 0)
        relative = `${hours} ${T.hora} ${minutes} ${T.minuto}`;
    else
        relative = `${minutes} ${T.minuto}`;

    const resetDate = GLib.DateTime.new_from_unix_local(Math.trunc(reset));
    const absolute = resetDate.format(days > 0 ? '%a %H:%M' : '%H:%M') ?? '–';
    return `${relative} · ${absolute}`;
}

function formatHour(hour) {
    return `${String(hour % 24).padStart(2, '0')}:00`;
}

function formatClock(timestamp) {
    return GLib.DateTime.new_from_unix_local(Math.trunc(timestamp)).format('%H:%M') ?? '–';
}

function formatDate(timestamp) {
    if (typeof timestamp !== 'number' || !Number.isFinite(timestamp))
        return '';
    return GLib.DateTime.new_from_unix_local(Math.trunc(timestamp)).format('%-d %b %H:%M') ?? '';
}

function formatWhen(timestamp) {
    if (typeof timestamp !== 'number' || !Number.isFinite(timestamp))
        return '';
    const day = date => new Date(date).setHours(0, 0, 0, 0);
    const days = Math.round((day(timestamp * 1000) - day(Date.now())) / 86400000);
    const label = days === 0 ? T.hoy : days === 1 ? T.manana
        : GLib.DateTime.new_from_unix_local(Math.trunc(timestamp)).format('%a');
    return `${label} ${formatClock(timestamp)}`;
}

function formatBytes(bytes) {
    if (typeof bytes !== 'number' || !Number.isFinite(bytes))
        return '–';
    return bytes >= 1073741824 ? `${(bytes / 1073741824).toFixed(1)} GB` : `${Math.round(bytes / 1048576)} MB`;
}

function formatMemory(used, total) {
    if (![used, total].every(v => typeof v === 'number' && Number.isFinite(v)))
        return '–';
    return total >= 1073741824
        ? `${(used / 1073741824).toFixed(1)}/${(total / 1073741824).toFixed(1)} GB`
        : `${formatBytes(used)} / ${formatBytes(total)}`;
}

function formatLoad(value) {
    if (typeof value !== 'number' || !Number.isFinite(value))
        return '–';
    if (value === 0)
        return '0%';
    if (value > 0 && value < 0.01)
        return '<0.01%';
    return `${value < 10 ? value.toFixed(value < 1 ? 2 : 1) : Math.round(value)}%`;
}

function toneClass(value) {
    if (typeof value !== 'number' || !Number.isFinite(value))
        return 'luse-accent';
    if (value >= 95)
        return 'luse-critical';
    if (value >= 80)
        return 'luse-warning';
    return 'luse-accent';
}

const ajuste = scroll => scroll.vadjustment ?? scroll.vscroll.adjustment;

const Flujo = GObject.registerClass(
class LuseFlujo extends Clutter.LayoutManager {
    _init(alFinal = false) {
        super._init();
        this._alFinal = alFinal;
        this._espacio = 4 * St.ThemeContext.get_for_stage(global.stage).scale_factor;
    }

    _hijos(contenedor) {
        return contenedor.get_children().filter(hijo => hijo.visible);
    }

    _lineas(contenedor, ancho) {
        const lineas = [];
        let linea = null;
        for (const hijo of this._hijos(contenedor)) {
            const [, natural] = hijo.get_preferred_width(-1);
            const w = ancho >= 0 ? Math.min(natural, ancho) : natural;
            const [, h] = hijo.get_preferred_height(w);
            if (!linea || (ancho >= 0 && linea.ancho + this._espacio + w > ancho)) {
                linea = {hijos: [], ancho: -this._espacio, alto: 0};
                lineas.push(linea);
            }
            linea.hijos.push([hijo, w, h]);
            linea.ancho += this._espacio + w;
            linea.alto = Math.max(linea.alto, h);
        }
        return lineas;
    }

    vfunc_get_preferred_width(contenedor, _alto) {
        const hijos = this._hijos(contenedor).map(hijo => hijo.get_preferred_width(-1));
        const minimo = Math.max(0, ...hijos.map(([min]) => min));
        const natural = hijos.reduce((total, [, nat]) => total + nat, 0) + this._espacio * Math.max(0, hijos.length - 1);
        return [minimo, natural];
    }

    vfunc_get_preferred_height(contenedor, ancho) {
        const lineas = this._lineas(contenedor, ancho);
        const alto = lineas.reduce((total, linea) => total + linea.alto, 0) + this._espacio * Math.max(0, lineas.length - 1);
        return [alto, alto];
    }

    vfunc_allocate(contenedor, caja) {
        const ancho = caja.get_width();
        let y = caja.y1;
        for (const linea of this._lineas(contenedor, ancho)) {
            let x = caja.x1 + (this._alFinal ? Math.max(0, ancho - linea.ancho) : 0);
            for (const [hijo, w, h] of linea.hijos) {
                const arriba = y + Math.floor((linea.alto - h) / 2);
                hijo.allocate(new Clutter.ActorBox({x1: x, y1: arriba, x2: x + w, y2: arriba + h}));
                x += w + this._espacio;
            }
            y += linea.alto + this._espacio;
        }
    }
});

const Rigida = GObject.registerClass(
class LuseRigida extends St.Bin {
    vfunc_get_preferred_height(ancho) {
        const [, natural] = super.vfunc_get_preferred_height(ancho);
        return [natural, natural];
    }
});

const ENLACES = {github: 'https://github.com/aleff-eco', portafolio: 'https://www.devaleff.com/'};

const CapaMenu = GObject.registerClass(
class LuseCapaMenu extends St.Widget {
    _init() {
        super._init({x_expand: true, visible: false});
        this.ancla = null;
        this.contenido = null;
    }

    mostrar(ancla, contenido) {
        this.destroy_all_children();
        this.ancla = ancla;
        this.contenido = contenido;
        if (contenido)
            this.add_child(contenido);
        this.visible = Boolean(contenido);
        this.queue_relayout();
    }

    vfunc_get_preferred_width(_altura) {
        return [0, 0];
    }

    vfunc_get_preferred_height(_ancho) {
        return [0, 0];
    }

    vfunc_allocate(caja) {
        this.set_allocation(caja);
        const hijo = this.contenido;
        if (!hijo || !this.ancla)
            return;
        const [, ancho] = hijo.get_preferred_width(-1);
        const [, alto] = hijo.get_preferred_height(ancho);
        const [ax, ay] = this.ancla.get_transformed_position();
        const [aw, ah] = this.ancla.get_transformed_size();
        const [cx, cy] = this.get_transformed_position();
        const [, py] = this.get_parent().get_transformed_position();
        let fondo = this.get_parent();
        while (fondo && !fondo.has_style_class_name?.('popup-menu-content'))
            fondo = fondo.get_parent();
        const margen = fondo ? fondo.get_theme_node().get_padding(St.Side.BOTTOM) : 0;
        const x = Math.round(ax + aw - ancho - cx);
        let y = Math.round(ay + ah - cy);
        if (y + alto > margen && ay - cy - alto >= py - cy)
            y = Math.round(ay - cy - alto);
        hijo.allocate(new Clutter.ActorBox({x1: x, y1: y, x2: x + ancho, y2: y + alto}));
    }
});

const UsageIndicator = GObject.registerClass(
class UsageIndicator extends PanelMenu.Button {
    _init(version) {
        super._init(0.0, T.cabecera);
        this._version = version;
        this._vista = 'main';
        this._infoItems = [];
        this._buildingInfo = false;
        this._closeGoDisponible = true;
        this._refreshing = false;
        this._forcePending = false;
        this._stopped = false;
        this._menuBackground = null;
        this._process = null;
        this._closeGoStatusProcess = null;
        this._closeGoToggleProcess = null;
        this._closeGoRevision = 0;
        this._closeGoVerifyTimeoutId = 0;
        this._renovarTimeoutId = 0;
        this._resetTimeoutId = 0;
        this._loginTimeoutId = 0;
        this._agregarTimeoutId = 0;
        this._savingPreferences = false;
        this._savePending = false;
        this._cuentas = {};
        this._avisos = {};
        this._errores = [];
        this._erroresVistos = 0;
        this._copiadoTimeoutId = 0;
        this._tab = 0;
        this._sampleTimeoutId = 0;
        this._extraProcesses = new Set();
        this._renovar = {};
        this._propio = {};
        this._cpuPrevious = null;
        this._cpu = null;
        this._memory = [null, null];
        this._gpu = null;
        this._gpuFiles = null;
        this._gpuProcess = null;
        this._metrics = {cpu: true, ram: true, gpu: true};
        this._settingsOpen = false;
        this._settingsItems = [];
        this._buildingSettings = false;
        this._barResizeIdleId = 0;
        this._bars = [];
        this._cancellable = new Gio.Cancellable();
        this._signals = [];
        this._data = {};
        this._serviceOrder = [];
        this._configDirectory = Gio.File.new_for_path(GLib.build_filenamev([
            GLib.get_user_config_dir(),
            'luse',
        ]));
        this._configFile = this._configDirectory.get_child('gnome.json');

        this._showFree = false;
        this._circleLayout = false;
        this._closeGo = false;
        this._loadPreferences();
        const closeGoIcon = icono('closego-symbolic');

        this._panelBox = new St.BoxLayout({style_class: 'luse-panel'});
        this._closeGoPanelIcon = new St.Icon({
            gicon: closeGoIcon,
            icon_size: PANEL_LOGO_SIZE,
            y_align: Clutter.ActorAlign.CENTER,
            visible: false,
        });
        this._panelEmpty = new St.Icon({
            gicon: icono('luse-symbolic'),
            icon_size: PANEL_LOGO_SIZE,
            y_align: Clutter.ActorAlign.CENTER,
        });
        this._panelBox.add_child(this._closeGoPanelIcon);
        this._panelBox.add_child(this._panelEmpty);
        this.add_child(this._panelBox);

        this.menu.box.add_style_class_name('luse-menu');
        this._createHeader();
        this._lista = new PopupMenu.PopupMenuSection();
        this._listaScroll = this._crearScroll(this._lista.actor, 'luse-scroll');
        this.menu.box.add_child(this._listaScroll);
        this._services = {};
        this._createEmptyState();
        this._createCloseGo(closeGoIcon);
        this._createRenovar();
        this._createResources();
        this._mainItems = [this._listaScroll, this._closeGoItem, this._renovarItem, this._resourcesItem];
        this._buildingSettings = true;
        this._createSettings();
        this._buildingSettings = false;
        this._buildingInfo = true;
        this._createInfo();
        this._buildingInfo = false;
        this._capa = new CapaMenu();
        this.menu.box.add_child(this._capa);
        this._connect(this.menu.actor, 'captured-event', (_actor, event) => {
            if (this._menuCuenta && event.type() === Clutter.EventType.BUTTON_PRESS &&
                !this._capa.contains(event.get_source()) && !this._capa.ancla?.contains(event.get_source()))
                this._cerrarMenuCuenta();
            return Clutter.EVENT_PROPAGATE;
        });
        this._showView('main');
        this._consultarCloseGo();
        this._connect(this.menu, 'open-state-changed', (_menu, isOpen) => {
            if (!isOpen) {
                this._stopSampling();
                this._showView('main');
                return;
            }
            this._limitarAltura();
            this._readMenuBackground();
            this._syncSegments();
            this.updateDisplay();
            this._refreshCloseGo();
            this._startSampling();
        });
        this.updateDisplay();
    }

    _connect(object, signal, callback) {
        this._signals.push([object, object.connect(signal, callback)]);
    }

    _loadPreferences() {
        this._configFile.load_contents_async(this._cancellable, (file, result) => {
            try {
                const [loaded, contents] = file.load_contents_finish(result);
                if (!loaded || this._stopped)
                    return;
                const data = JSON.parse(new TextDecoder().decode(contents));
                this._showFree = data.libre === true;
                this._circleLayout = data.circulo === true;
                this._tab = Number.isInteger(data.pestana) ? data.pestana : 0;
                this._erroresVistos = Number(data.erroresVistos) || 0;
                this._syncErrores();
                this._syncSegments();
                for (const metric of Object.keys(this._metrics))
                    this._metrics[metric] = data[metric] !== false;
                this._syncResources();
                this.updateDisplay();
            } catch (error) {
                if (!error.matches?.(Gio.IOErrorEnum, Gio.IOErrorEnum.NOT_FOUND) &&
                    !error.matches?.(Gio.IOErrorEnum, Gio.IOErrorEnum.CANCELLED))
                    console.error(`${T.cabecera}: ${error.message}`);
            }
        });
    }

    _savePreferences() {
        if (this._savingPreferences) {
            this._savePending = true;
            return;
        }
        try {
            try {
                this._configDirectory.make_directory_with_parents(null);
            } catch (error) {
                if (!error.matches?.(Gio.IOErrorEnum, Gio.IOErrorEnum.EXISTS))
                    throw error;
            }
            const contents = `${JSON.stringify({
                libre: this._showFree,
                circulo: this._circleLayout,
                pestana: this._tab,
                erroresVistos: this._erroresVistos,
                ...this._metrics,
            }, null, 2)}\n`;
            this._savingPreferences = true;
            this._configFile.replace_contents_bytes_async(
                new GLib.Bytes(new TextEncoder().encode(contents)),
                null,
                false,
                Gio.FileCreateFlags.REPLACE_DESTINATION,
                this._cancellable,
                (file, result) => {
                    try {
                        file.replace_contents_finish(result);
                    } catch (error) {
                        if (!error.matches?.(Gio.IOErrorEnum, Gio.IOErrorEnum.CANCELLED))
                            console.error(`${T.cabecera}: ${error.message}`);
                    } finally {
                        this._savingPreferences = false;
                        if (this._savePending && !this._stopped) {
                            this._savePending = false;
                            this._savePreferences();
                        }
                    }
                }
            );
        } catch (error) {
            this._savingPreferences = false;
            console.error(`${T.cabecera}: ${error.message}`);
        }
    }

    _createStaticItem(styleClass, seccion = this.menu) {
        const item = new PopupMenu.PopupBaseMenuItem({
            reactive: false,
            can_focus: false,
        });
        item.add_style_class_name('luse-static-item');
        item.add_style_class_name(styleClass);
        seccion.addMenuItem(item);
        if (this._buildingSettings)
            this._settingsItems.push(item);
        if (this._buildingInfo)
            this._infoItems.push(item);
        return item;
    }

    _createHeader() {
        const item = this._createStaticItem('luse-header-item');
        const row = new St.BoxLayout({x_expand: true, style_class: 'luse-header'});
        this._title = new St.Label({
            text: T.cabecera,
            x_expand: true,
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'luse-title',
        });
        this._backButton = this._createIconButton('go-previous-symbolic', T.volver, () => this._showView('main'));
        this._refreshButton = this._createIconButton('view-refresh-symbolic', T.actualizar, () => this.refresh(true));
        const infoIcono = new St.Widget({layout_manager: new Clutter.BinLayout(), style_class: 'luse-info-icon'});
        infoIcono.add_child(new St.Icon({
            icon_name: 'help-about-symbolic',
            icon_size: 16,
            x_align: Clutter.ActorAlign.CENTER,
            y_align: Clutter.ActorAlign.CENTER,
        }));
        this._erroresPunto = new St.Widget({
            visible: false,
            x_expand: true,
            y_expand: true,
            x_align: Clutter.ActorAlign.END,
            y_align: Clutter.ActorAlign.START,
            style_class: 'luse-dot',
        });
        infoIcono.add_child(this._erroresPunto);
        this._infoButton = this._createIconButton(infoIcono, T.informacion, () => this._showView('info'));
        this._settingsButton = this._createIconButton('emblem-system-symbolic', T.configuracion, () => this._showView('settings'));
        this._logo = new St.Icon({
            gicon: icono('luse'),
            icon_size: PANEL_LOGO_SIZE,
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'luse-logo',
        });
        row.add_child(this._backButton);
        row.add_child(this._logo);
        row.add_child(this._title);
        row.add_child(this._refreshButton);
        row.add_child(this._infoButton);
        row.add_child(this._settingsButton);
        item.add_child(row);
    }

    _createIconButton(icon, accessibleName, callback) {
        const button = new St.Button({
            can_focus: true,
            reactive: true,
            accessible_name: accessibleName,
            style_class: 'luse-icon-button',
            child: typeof icon === 'string' ? new St.Icon({icon_name: icon, icon_size: 16}) : icon,
        });
        this._connect(button, 'clicked', callback);
        return button;
    }

    _ensureService(id, servicio) {
        if (this._services[id])
            return this._services[id];
        const gicon = icono(`${servicio.toLowerCase()}-symbolic`);
        const signals = this._signals.length;
        const bars = this._bars.length;
        const panel = this._createPanelService(gicon);
        this._panelBox.add_child(panel.box);
        this._services[id] = {
            panel,
            menu: this._createServiceMenu(id, gicon),
            login: this._createLoginRow(id, gicon),
            signals: this._signals.slice(signals),
            bars: this._bars.slice(bars),
        };
        if (this._settingsOpen) {
            this._services[id].menu.item.visible = false;
            this._services[id].login.item.visible = false;
        }
        return this._services[id];
    }

    _pruneServices() {
        for (const [id, service] of Object.entries(this._services)) {
            if (id in this._cuentas || id in this._data)
                continue;
            for (const [object, signalId] of service.signals) {
                try {
                    object.disconnect(signalId);
                } catch (_error) {
                }
            }
            this._signals = this._signals.filter(signal => !service.signals.includes(signal));
            this._bars = this._bars.filter(bar => !service.bars.includes(bar));
            service.panel.box.destroy();
            service.menu.item.destroy();
            service.login.item.destroy();
            delete this._services[id];
        }
    }

    _createPanelService(gicon) {
        const icon = new St.Icon({gicon, icon_size: PANEL_LOGO_SIZE});
        const initials = new St.Label({
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'luse-panel-initials',
            visible: false,
        });
        const label = new St.Label({
            text: '–',
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'luse-panel-value',
        });
        const numberBox = new St.BoxLayout({style_class: 'luse-number'});
        numberBox.add_child(icon);
        numberBox.add_child(initials);
        numberBox.add_child(label);
        const circle = this._createCircle(gicon, PANEL_RING_SIZE);
        const box = new St.BoxLayout({style_class: 'luse-panel-service'});
        box.add_child(numberBox);
        box.add_child(circle.actor);
        return {box, numberBox, label, initials, ...circle};
    }

    _createCircle(gicon, size) {
        const ring = new St.DrawingArea({style_class: 'luse-ring luse-accent'});
        ring.set_size(size, size);
        const ringState = {value: null};
        this._connect(ring, 'repaint', area => this._drawRing(area, ringState.value));
        const icon = new St.Icon({
            gicon,
            icon_size: Math.round(size * 0.5),
            x_align: Clutter.ActorAlign.CENTER,
            y_align: Clutter.ActorAlign.CENTER,
        });
        const actor = new St.Widget({
            layout_manager: new Clutter.BinLayout(),
            style_class: 'luse-circle',
        });
        actor.set_size(size, size);
        actor.add_child(ring);
        actor.add_child(icon);
        return {actor, ring, ringState};
    }

    _drawQr(area) {
        const cr = area.get_context();
        const [width, height] = area.get_surface_size();
        const filas = this._avisos?.qr ?? [];
        const lado = filas.length + 4;
        const celda = Math.floor(Math.min(width, height) / lado);
        const margen = Math.floor((Math.min(width, height) - celda * lado) / 2);
        cr.setSourceRGB(1, 1, 1);
        cr.paint();
        cr.setSourceRGB(0, 0, 0);
        filas.forEach((fila, y) => [...fila].forEach((c, x) => {
            if (c === '1')
                cr.rectangle(margen + (x + 2) * celda, margen + (y + 2) * celda, celda, celda);
        }));
        cr.fill();
        cr.$dispose();
    }

    _drawRing(area, value) {
        const cr = area.get_context();
        const [width, height] = area.get_surface_size();
        const trackColor = area.get_parent().get_theme_node().get_foreground_color();
        const fillColor = area.get_theme_node().get_foreground_color();
        const lineWidth = Math.max(2, Math.round(Math.min(width, height) * 0.1));
        const radius = (Math.min(width, height) - lineWidth) / 2;
        const centerX = width / 2;
        const centerY = height / 2;
        cr.setOperator(Cairo.Operator.CLEAR);
        cr.paint();
        cr.setOperator(Cairo.Operator.OVER);
        cr.setLineWidth(lineWidth);
        cr.setLineCap(Cairo.LineCap.ROUND);
        cr.setSourceRGBA(
            trackColor.red / 255,
            trackColor.green / 255,
            trackColor.blue / 255,
            0.12
        );
        cr.arc(centerX, centerY, radius, 0, Math.PI * 2);
        cr.stroke();
        if (typeof value === 'number' && Number.isFinite(value)) {
            cr.setSourceRGBA(
                fillColor.red / 255,
                fillColor.green / 255,
                fillColor.blue / 255,
                fillColor.alpha / 255
            );
            cr.arc(
                centerX,
                centerY,
                radius,
                -Math.PI / 2,
                -Math.PI / 2 + Math.PI * 2 * Math.max(0, Math.min(100, value)) / 100
            );
            cr.stroke();
        }
        cr.$dispose();
    }

    _drawTrack(area) {
        const cr = area.get_context();
        const [width, height] = area.get_surface_size();
        const color = area.get_theme_node().get_foreground_color();
        cr.setOperator(Cairo.Operator.CLEAR);
        cr.paint();
        cr.setOperator(Cairo.Operator.OVER);
        cr.setLineWidth(height);
        cr.setLineCap(Cairo.LineCap.ROUND);
        cr.setSourceRGBA(color.red / 255, color.green / 255, color.blue / 255, 0.12);
        cr.moveTo(height / 2, height / 2);
        cr.lineTo(Math.max(height / 2, width - height / 2), height / 2);
        cr.stroke();
        cr.$dispose();
    }

    _createServiceMenu(name, gicon) {
        const item = this._createStaticItem('luse-service-item', this._lista);
        const content = new St.BoxLayout({
            vertical: true,
            x_expand: true,
            style_class: 'luse-service-content',
        });
        const top = new St.BoxLayout({x_expand: true, style_class: 'luse-service-top'});
        const logo = new St.Icon({
            gicon,
            icon_size: MENU_INDICATOR_SIZE,
            y_align: Clutter.ActorAlign.CENTER,
        });
        const circle = this._createCircle(gicon, MENU_INDICATOR_SIZE);
        const indicator = new St.Widget({
            layout_manager: new Clutter.BinLayout(),
            style_class: 'luse-menu-indicator',
        });
        indicator.set_size(MENU_INDICATOR_SIZE, MENU_INDICATOR_SIZE);
        indicator.add_child(logo);
        indicator.add_child(circle.actor);

        const identity = new St.BoxLayout({
            vertical: true,
            x_expand: true,
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'luse-identity',
        });
        const title = new St.Label({text: name, style_class: 'luse-service-name'});
        identity.add_child(title);
        const status = new St.Label({text: T.sinDatos, style_class: 'luse-status'});
        status.opacity = 178;
        identity.add_child(status);
        const login = new St.Button({
            label: T.iniciarSesionBoton,
            can_focus: true,
            reactive: true,
            visible: false,
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'luse-chip luse-chip-wide',
        });
        this._connect(login, 'clicked', () => this._login(name));
        const percent = new St.Label({
            text: '–',
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'luse-menu-percent',
        });
        top.add_child(indicator);
        top.add_child(identity);
        top.add_child(login);
        top.add_child(percent);
        content.add_child(top);

        const limits = {};
        for (const [label, valueKey, resetKey] of LIMITS) {
            const limit = this._createLimit(label);
            limits[valueKey] = {...limit, resetKey};
            content.add_child(limit.actor);
        }
        const resets = new St.BoxLayout({x_expand: true, visible: false, style_class: 'luse-resets'});
        const resetsLabel = new St.Label({text: '', x_expand: true, y_align: Clutter.ActorAlign.CENTER, style_class: 'luse-limit-value'});
        const resetsButton = new St.Button({
            label: T.aplicarReinicio,
            can_focus: true,
            reactive: true,
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'luse-chip luse-chip-wide',
        });
        this._connect(resetsButton, 'clicked', () => {
            Gio.AppInfo.launch_default_for_uri(REINICIOS[this._cuentas[name]?.servicio ?? name], null);
            this.menu.close();
        });
        resets.add_child(resetsLabel);
        resets.add_child(resetsButton);
        content.add_child(resets);
        item.add_child(content);
        return {
            item,
            indicator,
            logo,
            circle: circle.actor,
            ring: circle.ring,
            ringState: circle.ringState,
            title,
            status,
            login,
            percent,
            limits,
            resets,
            resetsLabel,
            resetsButton,
        };
    }

    _createEmptyState() {
        this._emptyItem = this._createStaticItem('luse-empty-item', this._lista);
        const label = new St.Label({
            text: T.iniciarSesion,
            x_expand: true,
            style_class: 'luse-empty-label',
        });
        label.clutter_text.line_wrap = true;
        label.opacity = 178;
        this._emptyItem.add_child(label);
    }

    _createLimit(label) {
        const actor = new St.BoxLayout({
            vertical: true,
            x_expand: true,
            style_class: 'luse-limit',
        });
        const labels = new St.BoxLayout({x_expand: true});
        const value = new St.Label({
            text: `${label} –`,
            x_expand: true,
            style_class: 'luse-limit-value',
        });
        const reset = new St.Label({
            text: '',
            x_align: Clutter.ActorAlign.END,
            style_class: 'luse-limit-reset',
        });
        reset.opacity = 178;
        labels.add_child(value);
        labels.add_child(reset);
        const track = new St.Widget({
            layout_manager: new Clutter.BinLayout(),
            x_expand: true,
            style_class: 'luse-bar',
        });
        const background = new St.DrawingArea({x_expand: true, y_expand: true});
        const fill = new St.Widget({
            x_align: Clutter.ActorAlign.START,
            y_align: Clutter.ActorAlign.FILL,
            style_class: 'luse-bar-fill luse-accent',
        });
        track.add_child(background);
        track.add_child(fill);
        const bar = {track, fill, value: 0};
        this._bars.push(bar);
        this._connect(background, 'repaint', area => this._drawTrack(area));
        this._connect(track, 'notify::width', () => this._queueBarResize());
        actor.add_child(labels);
        actor.add_child(track);
        return {actor, value, reset, bar};
    }

    _createLoginRow(name, gicon) {
        const item = this._createStaticItem('luse-service-item', this._lista);
        const row = new St.BoxLayout({x_expand: true, style_class: 'luse-service-top'});
        const logo = new St.Icon({gicon, icon_size: MENU_INDICATOR_SIZE, y_align: Clutter.ActorAlign.CENTER});
        logo.opacity = 128;
        const identity = new St.BoxLayout({
            vertical: true,
            x_expand: true,
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'luse-identity',
        });
        const title = new St.Label({text: name, style_class: 'luse-service-name'});
        identity.add_child(title);
        const status = new St.Label({text: T.sinSesion, style_class: 'luse-status'});
        status.opacity = 178;
        identity.add_child(status);
        const button = new St.Button({
            label: T.iniciarSesionBoton,
            can_focus: true,
            reactive: true,
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'luse-chip luse-chip-wide',
        });
        this._connect(button, 'clicked', () => this._login(name));
        row.add_child(logo);
        row.add_child(identity);
        row.add_child(button);
        item.add_child(row);
        item.visible = false;
        return {item, title, status, button};
    }

    _abrirTerminal(id) {
        this._luse(['--abrir-terminal', id], data => {
            if (!data.ok)
                Main.notify(T.cabecera, data.mensaje ?? T.cliNoInstalada);
        });
        this.menu.close();
    }

    _login(name) {
        if (this._cuentas[name]?.cli === false) {
            Gio.AppInfo.launch_default_for_uri(INSTALAR[this._cuentas[name].servicio ?? name], null);
            this.menu.close();
            return;
        }
        this._luse(['--iniciar-sesion', name], data => {
            if (!data.ok)
                Main.notify(T.cabecera, data.mensaje ?? T.cliNoInstalada);
        });
        this.menu.close();
        if (this._loginTimeoutId)
            GLib.Source.remove(this._loginTimeoutId);
        let attempts = 0;
        this._loginTimeoutId = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 15, () => {
            this._loadCuentas();
            if (++attempts < 20 && this._cuentas[name]?.sesion !== true)
                return GLib.SOURCE_CONTINUE;
            this._loginTimeoutId = 0;
            return GLib.SOURCE_REMOVE;
        });
    }

    _loadCuentas() {
        this._luse(['--cuentas'], data => this._applyCuentas(data));
    }

    _applyCuentas(data) {
        this._cuentas = data && typeof data === 'object' ? data : {};
        for (const [id, info] of Object.entries(this._cuentas))
            this._ensureService(id, info.servicio ?? id);
        this._pruneServices();
        if (Object.entries(this._cuentas).some(([name, info]) => info.sesion && info.activa !== false && !this._serviceOrder.includes(name)))
            this.refresh(true);
        this._syncServiceActors();
        this._syncCuentas();
    }

    _syncCuentas() {
        if (!this._accountsBox)
            return;
        this._accountsBox.destroy_all_children();
        let anclaMenu = null;
        let menuFlotante = null;
        const ids = Object.keys(this._cuentas);
        const activas = ids.filter(id => this._cuentas[id].activa !== false).length;
        for (const [indice, id] of ids.entries()) {
            const info = this._cuentas[id];
            const fila = new St.BoxLayout({vertical: true, x_expand: true, style_class: 'luse-account'});
            const line = new St.BoxLayout({x_expand: true, style_class: 'luse-setting-row'});
            const asa = new St.Bin({reactive: true, can_focus: true, track_hover: true, accessible_name: T.arrastrar,
                style_class: 'luse-drag-handle', y_align: Clutter.ActorAlign.CENTER,
                child: new St.Icon({icon_name: 'list-drag-handle-symbolic', icon_size: 16})});
            asa.connect('button-press-event', () => {
                this._arrastrar(asa, indice, ids);
                return Clutter.EVENT_STOP;
            });
            asa.connect('key-press-event', (_actor, event) => {
                const paso = {[Clutter.KEY_Up]: -1, [Clutter.KEY_Down]: 1}[event.get_key_symbol()];
                if (!paso || indice + paso < 0 || indice + paso >= ids.length)
                    return Clutter.EVENT_PROPAGATE;
                this._ordenar(ids, indice, indice + paso);
                return Clutter.EVENT_STOP;
            });
            line.add_child(asa);
            const avatar = new St.Bin({style_class: 'luse-avatar', y_align: Clutter.ActorAlign.CENTER,
                child: new St.Label({text: info.iniciales ?? '', x_align: Clutter.ActorAlign.CENTER, y_align: Clutter.ActorAlign.CENTER})});
            avatar.opacity = info.activa === false ? 128 : 255;
            const identity = new St.BoxLayout({vertical: true, x_expand: true, y_align: Clutter.ActorAlign.CENTER});
            const title = new St.Label({text: info.nombre ?? id});
            title.clutter_text.ellipsize = Pango.EllipsizeMode.END;
            identity.add_child(title);
            const detalle = new St.BoxLayout({style_class: 'luse-account-detail'});
            const status = new St.Label({
                text: [info.servicio ?? id, info.sesion ? info.plan : T.sinSesion].filter(Boolean).join(' · '),
                style_class: 'luse-note',
            });
            status.opacity = 178;
            detalle.add_child(status);
            if (info.barra === false) {
                const oculta = new St.Icon({icon_name: 'view-conceal-symbolic', icon_size: 12, y_align: Clutter.ActorAlign.CENTER});
                oculta.opacity = 178;
                detalle.add_child(oculta);
            }
            identity.add_child(detalle);
            line.add_child(avatar);
            line.add_child(identity);
            const toggle = new PopupMenu.Switch(info.activa !== false);
            toggle.reactive = false;
            const button = new St.Button({
                can_focus: true,
                reactive: !(info.activa !== false && activas < 2),
                accessible_name: info.etiqueta ?? id,
                y_align: Clutter.ActorAlign.CENTER,
                style_class: 'luse-switch-button',
                child: toggle,
            });
            button.opacity = button.reactive ? 255 : 128;
            button.connect('clicked', () => this._cuentaAccion('--activar-cuentas', JSON.stringify({[id]: info.activa === false})));
            line.add_child(button);
            const mas = new St.Button({can_focus: true, accessible_name: T.masOpciones, style_class: 'luse-icon-button',
                y_align: Clutter.ActorAlign.CENTER, child: new St.Icon({icon_name: 'view-more-symbolic', icon_size: 16})});
            mas.connect('clicked', () => {
                this._menuCuenta = this._menuCuenta === id ? null : id;
                this._confirmarCuenta = null;
                this._syncCuentas();
            });
            if (this._menuCuenta === id)
                anclaMenu = mas;
            line.add_child(mas);
            fila.add_child(line);

            const renombrar = () => {
                const entry = new St.Entry({text: info.alias ?? '', hint_text: info.original ?? '', can_focus: true, x_expand: true});
                entry.clutter_text.max_length = 24;
                identity.replace_child(title, entry);
                let hecho = false;
                const terminar = texto => {
                    if (hecho)
                        return;
                    hecho = true;
                    identity.replace_child(entry, title);
                    if (texto !== null)
                        this._cuentaAccion('--editar-cuentas', JSON.stringify({[id]: {alias: texto}}));
                };
                entry.clutter_text.connect('activate', () => terminar(entry.text));
                entry.clutter_text.connect('key-focus-out', () => terminar(entry.text));
                entry.clutter_text.connect('key-press-event', (_actor, event) => {
                    if (event.get_key_symbol() !== Clutter.KEY_Escape)
                        return Clutter.EVENT_PROPAGATE;
                    terminar(null);
                    return Clutter.EVENT_STOP;
                });
                entry.grab_key_focus();
                entry.clutter_text.set_selection(0, -1);
            };
            if (this._menuCuenta === id) {
                const menu = new St.BoxLayout({vertical: true, style_class: 'luse-account-menu'});
                if (this._menuBackground)
                    menu.set_style(`background-color: ${this._menuBackground};`);
                const opcion = (icon, texto, cb, activo = true) => {
                    const contenido = new St.BoxLayout({x_expand: true, style_class: 'luse-account-menu-item-box'});
                    contenido.add_child(new St.Icon({icon_name: icon, icon_size: 16, y_align: Clutter.ActorAlign.CENTER}));
                    contenido.add_child(new St.Label({text: texto, y_align: Clutter.ActorAlign.CENTER}));
                    const item = new St.Button({can_focus: true, reactive: activo, x_expand: true, style_class: 'luse-account-menu-item', child: contenido});
                    item.opacity = activo ? 255 : 97;
                    item.connect('clicked', () => {
                        this._menuCuenta = null;
                        cb();
                    });
                    menu.add_child(item);
                };
                opcion('document-edit-symbolic', T.renombrar, () => {
                    this._renombrarCuenta = id;
                    this._syncCuentas();
                });
                opcion(info.barra === false ? 'view-reveal-symbolic' : 'view-conceal-symbolic', info.barra === false ? T.mostrarBarra : T.ocultarBarra,
                    () => this._cuentaAccion('--editar-cuentas', JSON.stringify({[id]: {barra: info.barra === false}})));
                menu.add_child(new St.Widget({style_class: 'luse-account-menu-separator', x_expand: true}));
                if (!info.sesion)
                    opcion('avatar-default-symbolic', T.iniciarSesionBoton, () => this._login(id));
                else {
                    opcion('utilities-terminal-symbolic', T.abrirTerminal, () => this._abrirTerminal(id));
                    if (!info.predeterminada)
                        opcion('computer-symbolic', T.usarEquipo, () => this._cuentaAccion('--usar-cuenta', id));
                }
                opcion('system-log-out-symbolic', T.quitar, () => {
                    this._confirmarCuenta = id;
                    this._syncCuentas();
                });
                menuFlotante = menu;
            }

            if (this._confirmarCuenta === id) {
                const confirmar = new St.BoxLayout({x_expand: true, style_class: 'luse-account-confirm'});
                const pregunta = new St.Label({text: T.quitarPregunta, x_expand: true, y_align: Clutter.ActorAlign.CENTER, style_class: 'luse-note'});
                pregunta.clutter_text.line_wrap = true;
                confirmar.add_child(pregunta);
                const boton = (texto, cb) => {
                    const b = new St.Button({label: texto, can_focus: true, style_class: 'luse-chip', y_align: Clutter.ActorAlign.CENTER});
                    b.connect('clicked', cb);
                    confirmar.add_child(b);
                };
                boton(T.cancelar, () => {
                    this._confirmarCuenta = null;
                    this._syncCuentas();
                });
                boton(T.quitarBoton, () => {
                    this._confirmarCuenta = null;
                    this._cuentaAccion('--eliminar-cuenta', id);
                });
                fila.add_child(confirmar);
            }
            this._accountsBox.add_child(fila);
            if (this._renombrarCuenta === id) {
                this._renombrarCuenta = null;
                renombrar();
            }
        }
        this._capa?.mostrar(anclaMenu, menuFlotante);
    }

    _cerrarMenuCuenta() {
        if (!this._menuCuenta)
            return;
        this._menuCuenta = null;
        this._syncCuentas();
    }

    _ordenar(ids, origen, destino) {
        const orden = [...ids];
        orden.splice(destino, 0, orden.splice(origen, 1)[0]);
        this._cuentaAccion('--ordenar-cuentas', JSON.stringify(orden));
    }

    _arrastrar(asa, origen, ids) {
        const filas = this._accountsBox.get_children();
        let destino = origen;
        filas[origen].opacity = 128;
        const marcar = () => filas.forEach((fila, i) => {
            const util = destino !== origen && destino !== origen + 1;
            fila.remove_style_class_name('luse-drop-before');
            fila.remove_style_class_name('luse-drop-after');
            if (util && destino === i)
                fila.add_style_class_name('luse-drop-before');
            if (util && destino === filas.length && i === filas.length - 1)
                fila.add_style_class_name('luse-drop-after');
        });
        const mover = asa.connect('motion-event', (_actor, event) => {
            const [, y] = event.get_coords();
            destino = filas.filter(fila => y > fila.get_transformed_position()[1] + fila.height / 2).length;
            marcar();
            return Clutter.EVENT_STOP;
        });
        const soltar = asa.connect('button-release-event', () => {
            asa.disconnect(mover);
            asa.disconnect(soltar);
            filas[origen].opacity = 255;
            const final = destino > origen ? destino - 1 : destino;
            destino = origen;
            marcar();
            if (final !== origen)
                this._ordenar(ids, origen, final);
            return Clutter.EVENT_STOP;
        });
    }

    _cuentaAccion(bandera, valor) {
        this._luse([bandera, valor], data => {
            if (data?.ok === false && data.mensaje)
                Main.notify(T.cabecera, data.mensaje);
            this._loadCuentas();
            this.refresh(!['--editar-cuentas', '--ordenar-cuentas'].includes(bandera));
            this._luse(['--renovar-estado'], estado => {
                this._renovar = estado;
                this._syncRenovar();
            });
            if (bandera === '--agregar-cuenta') {
                let veces = 0;
                if (this._agregarTimeoutId)
                    GLib.Source.remove(this._agregarTimeoutId);
                this._agregarTimeoutId = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 15, () => {
                    this._loadCuentas();
                    if (++veces < 20)
                        return GLib.SOURCE_CONTINUE;
                    this._agregarTimeoutId = 0;
                    return GLib.SOURCE_REMOVE;
                });
            }
        });
    }

    _syncLogin() {
        for (const [name, service] of Object.entries(this._services)) {
            const row = service.login;
            const info = this._cuentas[name];
            row.item.visible = Boolean(info) && info.activa !== false && !info.sesion && !this._serviceOrder.includes(name) && !this._settingsOpen;
            if (info) {
                row.title.text = info.etiqueta ?? name;
                row.status.text = info.cli ? T.sinSesion : T.cliNoInstalada;
                row.button.label = info.cli ? T.iniciarSesionBoton : T.instalar;
            }
        }
    }

    _createSwitchRow({gicon = null, iconName = null, title, subtitle, accessibleName, onClick}) {
        const item = this._createStaticItem('luse-close-go-item');
        const row = new St.BoxLayout({x_expand: true, style_class: 'luse-close-go'});
        const iconSlot = new St.Widget({
            layout_manager: new Clutter.BinLayout(),
        });
        iconSlot.set_size(MENU_INDICATOR_SIZE, MENU_INDICATOR_SIZE);
        const icon = new St.Icon({
            icon_size: PANEL_LOGO_SIZE,
            x_align: Clutter.ActorAlign.CENTER,
            y_align: Clutter.ActorAlign.CENTER,
        });
        if (gicon)
            icon.gicon = gicon;
        else
            icon.icon_name = iconName;
        iconSlot.add_child(icon);

        const identity = new St.BoxLayout({
            vertical: true,
            x_expand: true,
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'luse-identity',
        });
        identity.add_child(new St.Label({
            text: title,
            style_class: 'luse-close-go-title',
        }));
        const subtitleLabel = new St.Label({
            text: subtitle,
            x_expand: true,
            style_class: 'luse-close-go-subtitle',
        });
        subtitleLabel.clutter_text.ellipsize = Pango.EllipsizeMode.END;
        subtitleLabel.opacity = 178;
        identity.add_child(subtitleLabel);

        const toggle = new PopupMenu.Switch(false);
        toggle.reactive = false;
        const button = new St.Button({
            can_focus: true,
            reactive: true,
            accessible_name: accessibleName,
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'luse-switch-button',
            child: toggle,
        });
        this._connect(button, 'clicked', onClick);
        row.add_child(iconSlot);
        row.add_child(identity);
        row.add_child(button);
        item.add_child(row);
        return {item, icon, subtitle: subtitleLabel, toggle, button};
    }

    _createCloseGo(gicon) {
        const row = this._createSwitchRow({
            gicon,
            title: T.closeGo,
            subtitle: T.closeGoDescripcion,
            accessibleName: T.activarCloseGo,
            onClick: () => this._toggleCloseGo(!this._closeGo),
        });
        this._closeGoItem = row.item;
        this._closeGoMenuIcon = row.icon;
        this._closeGoSwitch = row.toggle;
        this._closeGoButton = row.button;
    }

    _createRenovar() {
        const row = this._createSwitchRow({
            gicon: icono('freshstart-symbolic'),
            title: T.autoInicio,
            subtitle: T.autoInicioResumen,
            accessibleName: T.activarAutoInicio,
            onClick: () => this._cambiarRenovar({activo: this._renovar.activo !== true}),
        });
        this._renovarItem = row.item;
        this._renovarIcon = row.icon;
        this._renovarSubtitle = row.subtitle;
        this._renovarSwitch = row.toggle;
        this._renovarButton = row.button;
    }

    _createResources() {
        this._resourcesItem = this._createStaticItem('luse-resources-item');
        const box = new St.BoxLayout({vertical: true, x_expand: true, style_class: 'luse-resources'});
        const createRow = (name, values) => {
            const row = new St.BoxLayout({x_expand: true, style_class: 'luse-resource-row'});
            const label = new St.Label({text: name, x_expand: true, style_class: 'luse-data luse-data-name'});
            label.opacity = 178;
            row.add_child(label);
            const cells = {};
            for (const metric of ['cpu', 'ram', 'gpu']) {
                cells[metric] = new St.Label({text: values?.[metric] ?? '–', style_class: `luse-data luse-data-${metric}`});
                if (values)
                    cells[metric].opacity = 153;
                row.add_child(cells[metric]);
            }
            box.add_child(row);
            return cells;
        };
        this._headerRow = createRow('', {cpu: 'CPU', ram: 'RAM', gpu: 'GPU'});
        this._systemRow = createRow(T.sistema);
        this._ownRow = createRow('LUSE');
        this._resourcesItem.add_child(box);
    }

    _createSettings() {
        const item = this._createStaticItem('luse-settings-item');
        const box = new St.BoxLayout({vertical: true, x_expand: true, style_class: 'luse-settings'});
        this._pages = [0, 1, 2].map(() => new St.BoxLayout({vertical: true, x_expand: true, style_class: 'luse-tab-page'}));
        const [general, fresh, alerts] = this._pages;
        let destino = general;
        this._tabSegment = this._createSegmented([T.general, T.autoInicio, T.avisos], index => this._showTab(index), true);
        box.add_child(this._tabSegment.actor);
        for (const page of this._pages)
            box.add_child(page);
        const section = text => {
            const label = new St.Label({text, style_class: 'luse-section'});
            label.opacity = 153;
            destino.add_child(label);
        };
        const row = (text, ...children) => {
            const line = new St.BoxLayout({x_expand: true, style_class: 'luse-setting-row'});
            line.add_child(new St.Label({text, x_expand: true, y_align: Clutter.ActorAlign.CENTER}));
            for (const child of children)
                line.add_child(child);
            destino.add_child(line);
            return line;
        };
        const switchRow = (title, onClick) => {
            const toggle = new PopupMenu.Switch(false);
            toggle.reactive = false;
            const button = new St.Button({
                can_focus: true,
                reactive: true,
                accessible_name: title,
                y_align: Clutter.ActorAlign.CENTER,
                style_class: 'luse-switch-button',
                child: toggle,
            });
            this._connect(button, 'clicked', onClick);
            const line = new St.BoxLayout({x_expand: true, style_class: 'luse-setting-row'});
            const identity = new St.BoxLayout({vertical: true, x_expand: true, y_align: Clutter.ActorAlign.CENTER});
            identity.add_child(new St.Label({text: title}));
            const status = new St.Label({style_class: 'luse-note'});
            status.opacity = 178;
            identity.add_child(status);
            line.add_child(identity);
            line.add_child(button);
            destino.add_child(line);
            return {toggle, button, status};
        };

        section(T.cuentasTitulo);
        this._accountsBox = new St.BoxLayout({vertical: true, x_expand: true});
        destino.add_child(this._accountsBox);
        const agregar = this._crearChips();
        for (const servicio of ['Claude', 'Codex']) {
            const chip = this._createChip(`+ ${servicio}`, () => this._cuentaAccion('--agregar-cuenta', servicio));
            chip.add_style_class_name('luse-chip-wide');
            agregar.add_child(chip);
        }
        row(T.anadirCuenta, agregar);

        section(T.apariencia);
        this._usageSegment = this._createSegmented([T.usadoTitulo, T.libreTitulo], index => {
            this._showFree = index === 1;
            this._savePreferences();
            this._syncSegments();
            this.updateDisplay();
        });
        this._layoutSegment = this._createSegmented([T.numero, T.circulo], index => {
            this._circleLayout = index === 1;
            this._savePreferences();
            this._syncSegments();
            this.updateDisplay();
        });
        row(T.mostrar, this._usageSegment.actor);
        row(T.panel, this._layoutSegment.actor);
        this._metricChips = {};
        const metrics = this._crearChips();
        for (const metric of Object.keys(this._metrics)) {
            const chip = this._createChip(metric.toUpperCase(), () => {
                this._metrics[metric] = !this._metrics[metric];
                this._savePreferences();
                this._syncResources();
            });
            chip.add_style_class_name('luse-chip-wide');
            this._metricChips[metric] = chip;
            metrics.add_child(chip);
        }
        row(T.recursos, metrics);

        destino = fresh;
        this._renovarTab = switchRow(T.autoInicio, () => this._cambiarRenovar({activo: this._renovar.activo !== true}));
        const explanation = new St.Label({text: T.autoInicioExplicacion, x_expand: true, style_class: 'luse-note'});
        explanation.clutter_text.line_wrap = true;
        explanation.opacity = 178;
        destino.add_child(explanation);

        const cuentas = new St.BoxLayout({vertical: true, x_expand: true, style_class: 'luse-setting-stack'});
        cuentas.add_child(new St.Label({text: T.cuentas}));
        this._accountChipsBox = this._crearChips({x_expand: true}, false);
        const selector = new St.BoxLayout({vertical: true, x_expand: true});
        selector.add_child(this._accountChipsBox);
        cuentas.add_child(this._crearScroll(selector, 'luse-selector'));
        destino.add_child(cuentas);

        this._fromStepper = this._createStepper(-1, 1, delta => {
            const desde = Math.max(0, Math.min(23, this._desde() + delta));
            this._cambiarRenovar({desde, hasta: Math.max(this._hasta(), desde + 1)});
        });
        this._untilStepper = this._createStepper(-1, 1, delta => {
            const actual = this._hasta();
            const hasta = delta < 0
                ? Math.max(this._desde() + 1, actual >= 24 ? 23 : actual - 1)
                : actual >= 23 ? 24 : actual + 1;
            this._cambiarRenovar({hasta});
        });
        row(T.desde, this._fromStepper.actor);
        row(T.hasta, this._untilStepper.actor);

        this._dayChips = [];
        const days = this._crearChips();
        for (const [index, letter] of T.letrasDias.entries()) {
            const chip = this._createChip(letter, () => {
                const dias = (this._renovar.dias ?? []).filter(day => day !== index);
                if (!(this._renovar.dias ?? []).includes(index))
                    dias.push(index);
                this._cambiarRenovar({dias: dias.sort((a, b) => a - b)});
            });
            this._dayChips.push(chip);
            days.add_child(chip);
        }
        row(T.dias, days);

        this._previewLabel = new St.Label({x_expand: true, style_class: 'luse-note luse-data'});
        this._previewLabel.clutter_text.line_wrap = true;
        this._previewLabel.opacity = 178;
        this._historyLabel = new St.Label({x_expand: true, style_class: 'luse-note'});
        this._historyLabel.clutter_text.ellipsize = Pango.EllipsizeMode.END;
        this._historyLabel.opacity = 178;
        destino.add_child(this._previewLabel);
        destino.add_child(this._historyLabel);

        destino = alerts;
        const avisos = switchRow(T.avisosTitulo, () => this._cambiarAvisos({activo: this._avisos.activo !== true}));
        avisos.status.text = T.avisosResumen;
        this._avisosSwitch = avisos.toggle;

        this._avisosBox = new St.BoxLayout({vertical: true, x_expand: true});
        this._temaLabel = new St.Label({x_expand: true, y_align: Clutter.ActorAlign.CENTER, style_class: 'luse-data luse-tema'});
        this._temaLabel.clutter_text.ellipsize = Pango.EllipsizeMode.MIDDLE;
        const copiar = this._createIconButton('edit-copy-symbolic', T.copiar, () => {
            St.Clipboard.get_default().set_text(St.ClipboardType.CLIPBOARD, this._avisos.tema ?? '');
            this._mostrarPrueba(T.copiado);
        });
        const probar = this._createChip(T.probar, () => this._luse(['--avisos-probar'], data =>
            this._mostrarPrueba(data.ok ? T.enviado : T.noEnviado)));
        probar.add_style_class_name('luse-chip-wide');
        this._qrChip = this._createChip('QR', () => {
            this._qrBox.visible = !this._qrBox.visible;
            this._setChip(this._qrChip, this._qrBox.visible);
            this._avisosNota.text = this._qrBox.visible ? T.avisosQr : T.avisosAyuda;
        });
        const temaFila = new St.BoxLayout({x_expand: true, style_class: 'luse-setting-row'});
        temaFila.add_child(new St.Label({text: T.tema, y_align: Clutter.ActorAlign.CENTER}));
        temaFila.add_child(this._temaLabel);
        temaFila.add_child(copiar);
        temaFila.add_child(this._qrChip);
        temaFila.add_child(probar);
        this._avisosBox.add_child(temaFila);
        this._qrBox = new St.BoxLayout({vertical: true, x_expand: true, visible: false, style_class: 'luse-qr-box'});
        this._qrArea = new St.DrawingArea({x_align: Clutter.ActorAlign.CENTER, style_class: 'luse-qr'});
        this._connect(this._qrArea, 'repaint', area => this._drawQr(area));
        this._qrBox.add_child(this._qrArea);
        this._avisosBox.add_child(this._qrBox);
        this._avisosNota = new St.Label({text: T.avisosAyuda, x_expand: true, style_class: 'luse-note'});
        this._avisosNota.clutter_text.line_wrap = true;
        this._avisosNota.opacity = 178;
        this._avisosBox.add_child(this._avisosNota);
        this._umbralChips = {};
        const umbrales = this._crearChips();
        for (const umbral of UMBRALES) {
            const chip = this._createChip(String(umbral), () => {
                const actuales = (this._avisos.umbrales ?? []).filter(u => u !== umbral);
                if (!(this._avisos.umbrales ?? []).includes(umbral))
                    actuales.push(umbral);
                this._cambiarAvisos({umbrales: actuales.sort((a, b) => a - b)});
            });
            this._umbralChips[umbral] = chip;
            umbrales.add_child(chip);
        }
        const umbralFila = new St.BoxLayout({x_expand: true, style_class: 'luse-setting-row'});
        umbralFila.add_child(new St.Label({text: T.avisarAl, x_expand: true, y_align: Clutter.ActorAlign.CENTER}));
        umbralFila.add_child(umbrales);
        this._avisosBox.add_child(umbralFila);
        this._eventChips = {};
        const eventos = this._crearChips();
        for (const evento of EVENTOS) {
            const chip = this._createChip(T.eventos[evento], () => this._cambiarAvisos({
                eventos: {...this._avisos.eventos, [evento]: this._avisos.eventos?.[evento] === false},
            }));
            chip.add_style_class_name('luse-chip-wide');
            this._eventChips[evento] = chip;
            eventos.add_child(chip);
        }
        const eventoFila = new St.BoxLayout({x_expand: true, style_class: 'luse-setting-row'});
        eventoFila.add_child(new St.Label({text: T.avisarDe, x_expand: true, y_align: Clutter.ActorAlign.START}));
        eventoFila.add_child(eventos);
        this._avisosBox.add_child(eventoFila);
        destino.add_child(this._avisosBox);

        this._settingsScroll = this._crearScroll(box, 'luse-scroll');
        this._connect(ajuste(this._settingsScroll), 'notify::value', () => this._cerrarMenuCuenta());
        item.add_child(this._settingsScroll);
    }

    _createInfo() {
        const item = this._createStaticItem('luse-settings-item');
        const box = new St.BoxLayout({vertical: true, x_expand: true, style_class: 'luse-settings'});
        const section = text => {
            const label = new St.Label({text, style_class: 'luse-section'});
            label.opacity = 153;
            box.add_child(label);
        };
        const marca = new St.BoxLayout({x_expand: true, style_class: 'luse-info-brand'});
        marca.add_child(new St.Icon({gicon: icono('luse'), icon_size: MENU_INDICATOR_SIZE, y_align: Clutter.ActorAlign.CENTER}));
        const nombre = new St.BoxLayout({vertical: true, x_expand: true, y_align: Clutter.ActorAlign.CENTER});
        nombre.add_child(new St.Label({text: 'LUSE', style_class: 'luse-close-go-title'}));
        const version = new St.Label({text: this._version ? T.version(this._version) : '', style_class: 'luse-note'});
        version.opacity = 178;
        nombre.add_child(version);
        marca.add_child(nombre);
        box.add_child(marca);

        section(T.funciones);
        this._infoBox = new St.BoxLayout({vertical: true, x_expand: true, style_class: 'luse-info-list'});
        box.add_child(this._infoBox);

        section(T.registro);
        this._erroresVacio = new St.Label({text: T.sinErrores, x_expand: true, style_class: 'luse-note'});
        this._erroresVacio.opacity = 178;
        box.add_child(this._erroresVacio);
        this._erroresLista = new St.BoxLayout({vertical: true, x_expand: true});
        this._erroresScroll = this._crearScroll(this._erroresLista, 'luse-error-list');
        box.add_child(this._erroresScroll);
        this._erroresAcciones = new St.BoxLayout({x_align: Clutter.ActorAlign.END, style_class: 'luse-info-links'});
        const borrar = this._createChip(T.borrar, () => this._luse(['--borrar-errores'], data => this._aplicarErrores(data)));
        borrar.add_style_class_name('luse-chip-wide');
        this._copiarInforme = this._createChip(T.copiarInforme, () => {
            St.Clipboard.get_default().set_text(St.ClipboardType.CLIPBOARD, this._informeErrores());
            this._copiarInforme.child.text = T.copiado;
            if (this._copiadoTimeoutId)
                GLib.Source.remove(this._copiadoTimeoutId);
            this._copiadoTimeoutId = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 1500, () => {
                this._copiadoTimeoutId = 0;
                this._copiarInforme.child.text = T.copiarInforme;
                return GLib.SOURCE_REMOVE;
            });
        });
        this._copiarInforme.add_style_class_name('luse-chip-wide');
        this._erroresAcciones.add_child(borrar);
        this._erroresAcciones.add_child(this._copiarInforme);
        box.add_child(this._erroresAcciones);
        this._syncErrores();

        section(T.restablecer);
        const reset = new St.BoxLayout({x_expand: true, style_class: 'luse-setting-row'});
        this._resetHelp = new St.Label({text: T.restablecerAyuda, x_expand: true, y_align: Clutter.ActorAlign.CENTER, style_class: 'luse-note'});
        this._resetHelp.clutter_text.line_wrap = true;
        this._resetHelp.opacity = 178;
        this._resetButton = new St.Button({
            label: T.restablecer,
            can_focus: true,
            reactive: true,
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'luse-chip luse-chip-wide',
        });
        this._connect(this._resetButton, 'clicked', () => this._pressReset());
        reset.add_child(this._resetHelp);
        reset.add_child(this._resetButton);
        box.add_child(reset);

        section(T.creditos);
        const quien = new St.BoxLayout({vertical: true, x_expand: true});
        quien.add_child(new St.Label({text: 'Aleff Espinosa Cordova', style_class: 'luse-close-go-title'}));
        const rol = new St.Label({text: T.creador, style_class: 'luse-note'});
        rol.opacity = 178;
        quien.add_child(rol);
        box.add_child(quien);
        const autor = new St.BoxLayout({x_expand: true, style_class: 'luse-setting-row luse-info-links'});
        for (const [clave, texto] of [['github', 'GitHub'], ['portafolio', T.portafolio]]) {
            const enlace = new St.Button({label: texto, can_focus: true, y_align: Clutter.ActorAlign.CENTER, style_class: 'luse-chip luse-chip-wide'});
            this._connect(enlace, 'clicked', () => {
                this.menu.close();
                Gio.AppInfo.launch_default_for_uri(ENLACES[clave], null);
            });
            autor.add_child(enlace);
        }
        box.add_child(autor);
        this._infoScroll = this._crearScroll(box, 'luse-scroll');
        item.add_child(this._infoScroll);
    }

    _cargarErrores() {
        this._luse(['--errores'], data => this._aplicarErrores(data));
    }

    _aplicarErrores(data) {
        this._errores = Array.isArray(data) ? data : [];
        this._syncErrores();
    }

    _syncErrores() {
        if (!this._erroresLista)
            return;
        const ultimo = Math.max(0, ...this._errores.map(error => error.ts || 0));
        if (this._vista === 'info' && ultimo > this._erroresVistos) {
            this._erroresVistos = ultimo;
            this._savePreferences();
        }
        const nuevos = ultimo > this._erroresVistos;
        this._erroresPunto.visible = nuevos;
        this._infoButton.accessible_name = nuevos ? T.informacionErrores : T.informacion;
        const hay = this._errores.length > 0;
        this._erroresVacio.visible = !hay;
        this._erroresScroll.visible = this._erroresAcciones.visible = hay;
        this._erroresLista.destroy_all_children();
        for (const [indice, error] of [...this._errores].reverse().entries()) {
            const entrada = new St.BoxLayout({vertical: true, x_expand: true, style_class: indice ? 'luse-error luse-error-next' : 'luse-error'});
            const cabecera = new St.BoxLayout({x_expand: true, style_class: 'luse-error-head'});
            const origen = new St.Label({text: error.veces > 1 ? `${error.origen} ×${error.veces}` : `${error.origen ?? ''}`, x_expand: true, style_class: 'luse-note luse-error-origin'});
            origen.clutter_text.ellipsize = Pango.EllipsizeMode.END;
            const fecha = new St.Label({text: formatDate(error.ts), style_class: 'luse-note luse-data'});
            fecha.opacity = 178;
            cabecera.add_child(origen);
            cabecera.add_child(fecha);
            const mensaje = new St.Label({text: error.mensaje ?? '', x_expand: true, style_class: 'luse-note'});
            mensaje.opacity = 178;
            mensaje.clutter_text.line_wrap = true;
            mensaje.clutter_text.line_wrap_mode = Pango.WrapMode.WORD_CHAR;
            mensaje.clutter_text.reactive = true;
            mensaje.clutter_text.selectable = true;
            mensaje.clutter_text.connect('key-press-event', (texto, event) => {
                if (!(event.get_state() & Clutter.ModifierType.CONTROL_MASK) || ![Clutter.KEY_c, Clutter.KEY_C].includes(event.get_key_symbol()))
                    return Clutter.EVENT_PROPAGATE;
                St.Clipboard.get_default().set_text(St.ClipboardType.CLIPBOARD, texto.get_selection() || texto.text);
                return Clutter.EVENT_STOP;
            });
            entrada.add_child(cabecera);
            entrada.add_child(mensaje);
            this._erroresLista.add_child(entrada);
        }
    }

    _informeErrores() {
        return [`LUSE ${this._version} · GNOME Shell ${Config.PACKAGE_VERSION}`, '', ...this._errores.map(error =>
            `${new Date(error.ts * 1000).toISOString()} [${error.origen}]${error.veces > 1 ? ` ×${error.veces}` : ''}: ${error.mensaje}`)].join('\n');
    }

    _syncInfo() {
        if (!this._infoBox)
            return;
        this._infoBox.destroy_all_children();
        const cuentas = Object.values(this._cuentas ?? {});
        const filas = [
            [T.closeGo, this._closeGoDisponible ? '' : T.sinTapa,
                !this._closeGoDisponible ? T.noDisponible : this._closeGo ? T.activo : T.apagado, this._closeGo],
            [T.autoInicio, this._renovar.activo && this._renovar.proximo ? T.proximo(formatWhen(this._renovar.proximo)) : '',
                this._renovar.activo ? T.activo : T.apagado, this._renovar.activo === true],
            [T.avisosCelular, '', this._avisos.activo ? T.activos : T.apagados, this._avisos.activo === true],
            [T.comandoLuse, T.escribeLuse, T.instalado, true],
            [T.cuentasActivas, '', T.deTotal(cuentas.filter(c => c.activa !== false).length, cuentas.length), false],
        ];
        for (const [nombre, detalle, valor, activa] of filas) {
            const fila = new St.BoxLayout({x_expand: true, style_class: 'luse-info-row'});
            const izquierda = new St.BoxLayout({vertical: true, x_expand: true, y_align: Clutter.ActorAlign.CENTER});
            izquierda.add_child(new St.Label({text: nombre}));
            if (detalle) {
                const nota = new St.Label({text: detalle, style_class: 'luse-note'});
                nota.opacity = 178;
                izquierda.add_child(nota);
            }
            fila.add_child(izquierda);
            const estado = new St.Label({text: valor, y_align: Clutter.ActorAlign.CENTER, style_class: activa ? 'luse-note luse-accent' : 'luse-note'});
            if (!activa)
                estado.opacity = 178;
            fila.add_child(estado);
            this._infoBox.add_child(fila);
        }
    }

    _consultarCloseGo() {
        let process;
        try {
            process = Gio.Subprocess.new([this._closeGoExecutable(), 'soporte'], Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_SILENCE);
        } catch (error) {
            console.error(`${T.closeGo}: ${error.message}`);
            return;
        }
        this._extraProcesses.add(process);
        process.communicate_utf8_async(null, this._cancellable, (source, result) => {
            try {
                const [, stdout] = source.communicate_utf8_finish(result);
                if (!this._stopped && source.get_successful()) {
                    this._closeGoDisponible = stdout.trim() !== 'sin-tapa';
                    this._showView(this._vista);
                }
            } catch (error) {
                if (!this._stopped)
                    console.error(`${T.closeGo}: ${error.message}`);
            } finally {
                this._extraProcesses.delete(source);
            }
        });
    }

    _setResetConfirm(confirm) {
        this._resetConfirm = confirm;
        this._resetButton.label = confirm ? T.confirmar : T.restablecer;
        this._resetHelp.text = confirm ? T.restablecerAviso : T.restablecerAyuda;
        this._resetButton.remove_style_class_name('luse-reset-confirm');
        if (confirm)
            this._resetButton.add_style_class_name('luse-reset-confirm');
        if (this._resetTimeoutId) {
            GLib.Source.remove(this._resetTimeoutId);
            this._resetTimeoutId = 0;
        }
        if (confirm) {
            this._resetTimeoutId = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 5, () => {
                this._resetTimeoutId = 0;
                this._setResetConfirm(false);
                return GLib.SOURCE_REMOVE;
            });
        }
    }

    _pressReset() {
        if (!this._resetConfirm) {
            this._setResetConfirm(true);
            return;
        }
        this._setResetConfirm(false);
        this._showFree = false;
        this._circleLayout = false;
        for (const metric of Object.keys(this._metrics))
            this._metrics[metric] = true;
        this._savePreferences();
        this._setCloseGoState(false);
        this._propio = {};
        this._syncSegments();
        this._syncResources();
        this.updateDisplay();
        this._luse(['--restablecer'], data => {
            this._renovar = data;
            this._syncRenovar();
            this.refresh(true);
            this._loadExtras();
        });
    }

    _createChip(label, callback) {
        const texto = new St.Label({text: label, x_align: Clutter.ActorAlign.CENTER, y_align: Clutter.ActorAlign.CENTER});
        texto.clutter_text.ellipsize = Pango.EllipsizeMode.END;
        const chip = new St.Button({
            child: texto,
            can_focus: true,
            reactive: true,
            accessible_name: label,
            style_class: 'luse-chip',
        });
        this._connect(chip, 'clicked', callback);
        return chip;
    }

    _crearChips(props = {}, alFinal = true) {
        return new St.Widget({layout_manager: new Flujo(alFinal), y_align: Clutter.ActorAlign.CENTER, ...props});
    }

    _crearScroll(hijo, styleClass) {
        const scroll = new St.ScrollView({
            x_expand: true,
            hscrollbar_policy: St.PolicyType.NEVER,
            vscrollbar_policy: St.PolicyType.AUTOMATIC,
            overlay_scrollbars: true,
            style_class: styleClass,
        });
        const lienzo = new St.BoxLayout({vertical: true, x_expand: true});
        lienzo.add_child(new Rigida({child: hijo, x_expand: true}));
        if (scroll.add_actor)
            scroll.add_actor(lienzo);
        else
            scroll.set_child(lienzo);
        return scroll;
    }

    _limitarAltura() {
        const monitor = Main.layoutManager.findIndexForActor(this);
        const area = Main.layoutManager.getWorkAreaForMonitor(monitor >= 0 ? monitor : Main.layoutManager.primaryIndex);
        const escala = St.ThemeContext.get_for_stage(global.stage).scale_factor;
        const margenes = this.menu.actor.margin_top + this.menu.actor.margin_bottom;
        this.menu.actor.style = `max-height: ${Math.round((area.height - margenes) / escala)}px;`;
    }

    _createStepper(less, more, callback) {
        const actor = new St.BoxLayout({style_class: 'luse-stepper'});
        const minus = this._createIconButton('list-remove-symbolic', T.restar, () => callback(less));
        const value = new St.Label({
            text: '–',
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'luse-stepper-value luse-data',
        });
        const plus = this._createIconButton('list-add-symbolic', T.sumar, () => callback(more));
        actor.add_child(minus);
        actor.add_child(value);
        actor.add_child(plus);
        return {actor, value, minus, plus};
    }

    _desde() {
        return Number.isInteger(this._renovar.desde) ? this._renovar.desde : 6;
    }

    _hasta() {
        return Number.isInteger(this._renovar.hasta) ? this._renovar.hasta : 24;
    }

    _showView(vista) {
        this._vista = vista;
        const main = vista === 'main';
        this._settingsOpen = !main;
        this._cerrarMenuCuenta();
        for (const item of this._mainItems)
            item.visible = main && (item !== this._closeGoItem || this._closeGoDisponible);
        for (const item of this._settingsItems)
            item.visible = vista === 'settings';
        for (const item of this._infoItems)
            item.visible = vista === 'info';
        this._backButton.visible = !main;
        this._refreshButton.visible = main;
        this._infoButton.visible = main;
        this._settingsButton.visible = main;
        this._title.text = {main: T.cabecera, settings: T.configuracion, info: T.informacion}[vista];
        this._logo.visible = main;
        this._syncServiceActors();
        this._syncResources();
        if (vista === 'settings') {
            ajuste(this._settingsScroll).value = 0;
            this._syncRenovar();
        }
        if (vista === 'info') {
            ajuste(this._infoScroll).value = 0;
            this._syncInfo();
            this._syncErrores();
            this._cargarErrores();
        }
    }

    _setStepperEnabled(button, enabled) {
        button.reactive = enabled;
        button.can_focus = enabled;
        button.opacity = enabled ? 255 : 77;
    }

    _syncRenovar() {
        if (this._stopped)
            return;
        const renovar = this._renovar;
        const activo = renovar.activo === true;
        this._renovarSwitch.state = activo;
        this._renovarTab.toggle.state = activo;
        this._renovarTab.status.text = this._renovarSubtitle.text = !activo ? T.autoInicioResumen
            : renovar.proximo ? T.proximo(formatWhen(renovar.proximo)) : T.sinPendientes;
        this._renovarButton.accessible_name = activo ? T.desactivarAutoInicio : T.activarAutoInicio;
        this._renovarIcon.remove_style_class_name('luse-accent');
        if (activo)
            this._renovarIcon.add_style_class_name('luse-accent');

        this._accountChipsBox.destroy_all_children();
        if (!(renovar.disponibles ?? []).length) {
            const vacio = new St.Label({text: '–', style_class: 'luse-note'});
            vacio.opacity = 178;
            this._accountChipsBox.add_child(vacio);
        }
        for (const name of renovar.disponibles ?? []) {
            const chip = this._createChip(renovar.etiquetas?.[name] ?? name, () => {
                const cuentas = {...this._renovar.cuentas};
                cuentas[name] = cuentas[name] !== true;
                this._cambiarRenovar({cuentas});
            });
            chip.add_style_class_name('luse-chip-wide');
            this._setChip(chip, renovar.cuentas?.[name] === true);
            this._accountChipsBox.add_child(chip);
        }
        const desde = this._desde();
        const hasta = this._hasta();
        this._fromStepper.value.text = formatHour(desde);
        this._untilStepper.value.text = hasta >= 24 ? T.todoElDia : formatHour(hasta);
        this._setStepperEnabled(this._fromStepper.minus, desde > 0);
        this._setStepperEnabled(this._fromStepper.plus, desde < 23);
        this._setStepperEnabled(this._untilStepper.minus, hasta > desde + 1);
        this._setStepperEnabled(this._untilStepper.plus, hasta < 24);
        for (const [index, chip] of this._dayChips.entries())
            this._setChip(chip, (renovar.dias ?? []).includes(index));

        const windows = (renovar.vista ?? []).map(([start, end]) => `${formatClock(start)}–${formatClock(end)}`);
        this._previewLabel.visible = windows.length > 0;
        this._previewLabel.text = `${T.ventanas}: ${windows.join(' · ')}`;
        const last = (renovar.historial ?? []).at(-1);
        this._historyLabel.visible = Boolean(last);
        if (last) {
            this._historyLabel.text = `${last.ok ? '✓' : '✗'} ${last.cuenta} · ${formatWhen(last.ts)}${
                last.ok && last.tokens ? ` · ${last.tokens} tokens` : ''}${!last.ok && last.error ? ` · ${last.error}` : ''}`;
        }
    }

    _setChip(chip, active) {
        chip.remove_style_class_name('luse-chip-active');
        if (active)
            chip.add_style_class_name('luse-chip-active');
    }

    _luse(args, callback) {
        if (this._stopped)
            return;
        let process;
        try {
            process = Gio.Subprocess.new(
                [GLib.build_filenamev([GLib.get_home_dir(), '.local', 'bin', 'luse']), ...args],
                Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_PIPE
            );
        } catch (error) {
            console.error(`${T.cabecera}: ${error.message}`);
            return;
        }
        this._extraProcesses.add(process);
        process.communicate_utf8_async(null, this._cancellable, (source, result) => {
            try {
                const [, stdout, stderr] = source.communicate_utf8_finish(result);
                if (!source.get_successful())
                    throw new Error(stderr.trim() || T.procesoTermino('luse', source.get_exit_status()));
                if (!this._stopped)
                    callback(JSON.parse(stdout));
            } catch (error) {
                if (!this._stopped)
                    console.error(`${T.cabecera}: ${error.message}`);
            } finally {
                this._extraProcesses.delete(source);
            }
        });
    }

    _loadExtras() {
        this._loadCuentas();
        this._luse(['--renovar-estado'], data => {
            this._renovar = data;
            this._syncRenovar();
        });
        this._luse(['--recursos'], data => {
            this._propio = data;
            this._syncResources();
        });
        this._luse(['--avisos-estado'], data => {
            this._avisos = data;
            this._syncAvisos();
        });
        this._cargarErrores();
    }

    _syncAvisos() {
        if (this._stopped || !this._avisosSwitch)
            return;
        const activo = this._avisos.activo === true;
        this._avisosSwitch.state = activo;
        this._avisosBox.visible = activo && Boolean(this._avisos.tema);
        this._temaLabel.text = this._avisos.tema ?? '';
        this._qrChip.visible = (this._avisos.qr ?? []).length > 0;
        this._qrArea.queue_repaint();
        for (const [umbral, chip] of Object.entries(this._umbralChips))
            this._setChip(chip, (this._avisos.umbrales ?? []).includes(Number(umbral)));
        for (const [evento, chip] of Object.entries(this._eventChips))
            this._setChip(chip, this._avisos.eventos?.[evento] !== false);
    }

    _cambiarAvisos(cambios) {
        this._avisos = {...this._avisos, ...cambios};
        this._syncAvisos();
        this._luse(['--avisos-config', JSON.stringify(cambios)], data => {
            this._avisos = data;
            this._syncAvisos();
        });
    }

    _mostrarPrueba(texto) {
        this._avisosNota.text = texto;
        if (this._pruebaTimeoutId)
            GLib.Source.remove(this._pruebaTimeoutId);
        this._pruebaTimeoutId = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 4, () => {
            this._pruebaTimeoutId = 0;
            this._avisosNota.text = this._qrBox.visible ? T.avisosQr : T.avisosAyuda;
            return GLib.SOURCE_REMOVE;
        });
    }

    _cambiarRenovar(cambios) {
        this._renovar = {...this._renovar, ...cambios};
        this._syncRenovar();
        this._luse(['--renovar-config', JSON.stringify(cambios)], data => {
            this._renovar = data;
            this._syncRenovar();
        });
        if (this._renovarTimeoutId)
            GLib.Source.remove(this._renovarTimeoutId);
        this._renovarTimeoutId = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 4, () => {
            this._renovarTimeoutId = 0;
            this._luse(['--renovar-estado'], data => {
                this._renovar = data;
                this._syncRenovar();
            });
            return GLib.SOURCE_REMOVE;
        });
    }

    _sampleSystem() {
        try {
            const [, stat] = GLib.file_get_contents('/proc/stat');
            const fields = new TextDecoder().decode(stat).split('\n')[0].trim().split(/\s+/).slice(1, 9).map(Number);
            const idle = fields[3] + fields[4];
            const total = fields.reduce((sum, value) => sum + value, 0);
            if (this._cpuPrevious && total > this._cpuPrevious[1])
                this._cpu = 100 * (1 - (idle - this._cpuPrevious[0]) / (total - this._cpuPrevious[1]));
            this._cpuPrevious = [idle, total];
            const [, meminfo] = GLib.file_get_contents('/proc/meminfo');
            const memory = {};
            for (const line of new TextDecoder().decode(meminfo).split('\n')) {
                const [key, value] = line.split(':');
                if (value)
                    memory[key] = parseInt(value, 10) * 1024;
            }
            this._memory = [memory.MemTotal - memory.MemAvailable, memory.MemTotal];
        } catch (error) {
            console.error(`${T.cabecera}: ${error.message}`);
        }
        if (this._metrics.gpu)
            this._sampleGpu();
        this._syncResources();
    }

    _sampleGpu() {
        if (this._gpuFiles === null) {
            this._gpuFiles = [];
            const drm = Gio.File.new_for_path('/sys/class/drm');
            try {
                const entries = drm.enumerate_children('standard::name', Gio.FileQueryInfoFlags.NONE, null);
                let info;
                while ((info = entries.next_file(null))) {
                    const path = `/sys/class/drm/${info.get_name()}/device/gpu_busy_percent`;
                    if (/^card\d+$/.test(info.get_name()) && GLib.file_test(path, GLib.FileTest.EXISTS))
                        this._gpuFiles.push(path);
                }
            } catch (_error) {
            }
        }
        if (this._gpuFiles.length > 0) {
            const values = this._gpuFiles.map(path => {
                try {
                    return parseInt(new TextDecoder().decode(GLib.file_get_contents(path)[1]), 10);
                } catch (_error) {
                    return NaN;
                }
            }).filter(Number.isFinite);
            this._gpu = values.length ? Math.max(...values) : null;
            return;
        }
        const nvidia = GLib.find_program_in_path('nvidia-smi');
        if (!nvidia || this._gpuProcess)
            return;
        try {
            this._gpuProcess = Gio.Subprocess.new(
                [nvidia, '--query-gpu=utilization.gpu', '--format=csv,noheader,nounits'],
                Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_SILENCE
            );
        } catch (_error) {
            return;
        }
        this._gpuProcess.communicate_utf8_async(null, this._cancellable, (source, result) => {
            try {
                const [, stdout] = source.communicate_utf8_finish(result);
                const values = stdout.trim().split('\n').map(Number).filter(Number.isFinite);
                this._gpu = values.length ? Math.max(...values) : null;
                this._syncResources();
            } catch (_error) {
            } finally {
                this._gpuProcess = null;
            }
        });
    }

    _syncResources() {
        if (this._stopped)
            return;
        this._systemRow.cpu.text = formatLoad(this._cpu);
        this._systemRow.ram.text = formatMemory(this._memory[0], this._memory[1]);
        this._systemRow.gpu.text = formatLoad(this._gpu);
        this._ownRow.cpu.text = formatLoad(this._propio.cpu);
        this._ownRow.ram.text = formatBytes(this._propio.ram);
        this._ownRow.gpu.text = formatLoad(this._propio.gpu);
        for (const row of [this._headerRow, this._systemRow, this._ownRow]) {
            for (const metric of Object.keys(this._metrics))
                row[metric].visible = this._metrics[metric];
        }
        this._resourcesItem.visible = !this._settingsOpen && Object.values(this._metrics).some(Boolean);
        for (const [metric, chip] of Object.entries(this._metricChips ?? {}))
            this._setChip(chip, this._metrics[metric]);
    }

    _startSampling() {
        this._stopSampling();
        this._cpuPrevious = null;
        this._cpu = null;
        this._sampleSystem();
        this._loadExtras();
        let ticks = 0;
        this._sampleTimeoutId = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 2, () => {
            this._sampleSystem();
            if (++ticks % 15 === 0)
                this._loadExtras();
            return GLib.SOURCE_CONTINUE;
        });
    }

    _stopSampling() {
        if (this._sampleTimeoutId) {
            GLib.Source.remove(this._sampleTimeoutId);
            this._sampleTimeoutId = 0;
        }
    }

    _createSegmented(labels, callback, expand = false) {
        const actor = new St.Widget({
            layout_manager: new Clutter.BinLayout(),
            style_class: 'luse-segmented',
            x_expand: expand,
        });
        const background = new St.DrawingArea({x_expand: true, y_expand: true});
        const buttons = new St.BoxLayout({style_class: 'luse-segmented-buttons', x_expand: expand});
        const segment = {actor, buttons: []};
        this._connect(background, 'repaint', area => this._drawTrack(area));
        for (const [index, label] of labels.entries()) {
            const button = new St.Button({
                label,
                can_focus: true,
                reactive: true,
                x_expand: expand,
                style_class: 'luse-segment-button',
            });
            this._connect(button, 'clicked', () => callback(index));
            buttons.add_child(button);
            segment.buttons.push(button);
        }
        actor.add_child(background);
        actor.add_child(buttons);
        return segment;
    }

    _readMenuBackground() {
        let actor = this.menu.box;
        while (actor) {
            const color = actor.get_theme_node?.().get_background_color();
            if (color && color.alpha > 0) {
                this._menuBackground = `rgba(${color.red}, ${color.green}, ${color.blue}, ${color.alpha / 255})`;
                return;
            }
            actor = actor.get_parent?.();
        }
    }

    _syncSegments() {
        this._setSegment(this._usageSegment, this._showFree ? 1 : 0);
        this._setSegment(this._layoutSegment, this._circleLayout ? 1 : 0);
        this._setSegment(this._tabSegment, this._tab);
        for (const [index, page] of this._pages.entries())
            page.visible = index === this._tab;
    }

    _showTab(index) {
        this._tab = index;
        this._savePreferences();
        this._syncSegments();
        if (index === 1)
            this._syncRenovar();
    }

    _setSegment(segment, active) {
        for (const [index, button] of segment.buttons.entries()) {
            const isActive = index === active;
            button.set_style_class_name(
                `luse-segment-button ${isActive ? 'luse-segment-button-active' : 'luse-segment-button-inactive'}`
            );
            button.set_style(isActive && this._menuBackground
                ? `background-color: ${this._menuBackground};`
                : null);
            button.opacity = isActive ? 255 : 178;
        }
    }

    _setTone(actor, value) {
        for (const className of TONE_CLASSES)
            actor.remove_style_class_name(className);
        actor.add_style_class_name(toneClass(value));
    }

    _setPanelNumberTone(actor, value) {
        actor.remove_style_class_name('luse-warning');
        actor.remove_style_class_name('luse-critical');
        if (typeof value === 'number' && Number.isFinite(value) && value >= 80)
            actor.add_style_class_name(value >= 95 ? 'luse-critical' : 'luse-warning');
    }

    _setData(data) {
        const nextData = {};
        const serviceOrder = [];
        if (data && typeof data === 'object' && !Array.isArray(data)) {
            for (const [name, usage] of Object.entries(data)) {
                const info = usage && typeof usage === 'object' ? usage : {};
                this._ensureService(name, info.servicio ?? name);
                nextData[name] = info;
                serviceOrder.push(name);
            }
        }
        this._data = nextData;
        this._serviceOrder = serviceOrder;
        this._pruneServices();
    }

    _panelVacio() {
        return !this._serviceOrder.some(name => this._data[name]?.barra !== false);
    }

    _syncServiceActors() {
        const visibleServices = new Set(this._serviceOrder);
        for (const [name, service] of Object.entries(this._services)) {
            const visible = visibleServices.has(name);
            service.panel.box.visible = visible && this._data[name]?.barra !== false;
            service.menu.item.visible = visible && !this._settingsOpen;
        }

        const empty = this._serviceOrder.length === 0;
        this._emptyItem.visible = empty && !this._settingsOpen &&
            !Object.values(this._cuentas ?? {}).some(info => info.activa !== false && !info.sesion);
        this._syncLogin();
        this._panelEmpty.visible = this._panelVacio() && !this._closeGo;
        for (const [index, name] of this._serviceOrder.entries()) {
            const service = this._services[name];
            this._panelBox.set_child_at_index(service.panel.box, index + 2);
            this._lista.box.set_child_at_index(service.menu.item, index);
        }
        if (empty)
            this._lista.box.set_child_at_index(this._emptyItem, 0);
        let posicion = this._serviceOrder.length + (empty ? 1 : 0);
        for (const service of Object.values(this._services)) {
            if (service.login.item.visible)
                this._lista.box.set_child_at_index(service.login.item, posicion++);
        }
    }

    _setCloseGoState(active) {
        this._closeGo = active;
        this._closeGoPanelIcon.visible = active;
        this._panelEmpty.visible = this._panelVacio() && !active;
        this._closeGoSwitch.state = active;
        this._closeGoButton.accessible_name = active
            ? T.desactivarCloseGo
            : T.activarCloseGo;
        this._closeGoMenuIcon.remove_style_class_name('luse-accent');
        if (active)
            this._closeGoMenuIcon.add_style_class_name('luse-accent');
    }

    _setCloseGoBusy(busy) {
        if (!this._closeGoButton || this._stopped)
            return;
        this._closeGoButton.reactive = !busy;
        this._closeGoButton.can_focus = !busy;
    }

    _closeGoExecutable() {
        return GLib.build_filenamev([
            GLib.get_home_dir(), '.local', 'bin', 'close-go',
        ]);
    }

    _refreshCloseGo() {
        if (this._stopped || this._closeGoStatusProcess || this._closeGoToggleProcess)
            return;
        const revision = this._closeGoRevision;
        let process;
        try {
            process = Gio.Subprocess.new(
                [this._closeGoExecutable(), 'estado'],
                Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_PIPE
            );
            this._closeGoStatusProcess = process;
        } catch (error) {
            console.error(`${T.closeGo}: ${error.message}`);
            return;
        }
        process.communicate_utf8_async(null, this._cancellable, (source, result) => {
            try {
                const [, stdout, stderr] = source.communicate_utf8_finish(result);
                if (!source.get_successful())
                    throw new Error(stderr.trim() || T.procesoTermino('close-go', source.get_exit_status()));
                const state = stdout.trim();
                if (state !== 'activo' && state !== 'inactivo')
                    throw new Error(T.estadoDesconocido(state));
                if (!this._stopped && revision === this._closeGoRevision)
                    this._setCloseGoState(state === 'activo');
            } catch (error) {
                if (!this._stopped)
                    console.error(`${T.closeGo}: ${error.message}`);
            } finally {
                if (this._closeGoStatusProcess === source)
                    this._closeGoStatusProcess = null;
            }
        });
    }

    _toggleCloseGo(active) {
        if (this._stopped || this._closeGoToggleProcess)
            return;
        const previous = this._closeGo;
        const revision = ++this._closeGoRevision;
        this._setCloseGoState(active);
        this._setCloseGoBusy(true);
        let process;
        try {
            process = Gio.Subprocess.new(
                [this._closeGoExecutable(), active ? 'on' : 'off'],
                Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_PIPE
            );
            this._closeGoToggleProcess = process;
        } catch (error) {
            this._setCloseGoState(previous);
            this._setCloseGoBusy(false);
            console.error(`${T.closeGo}: ${error.message}`);
            return;
        }
        process.communicate_utf8_async(null, this._cancellable, (source, result) => {
            let successful = false;
            try {
                const [, , stderr] = source.communicate_utf8_finish(result);
                if (!source.get_successful())
                    throw new Error(stderr.trim() || T.procesoTermino('close-go', source.get_exit_status()));
                successful = true;
            } catch (error) {
                if (!this._stopped && revision === this._closeGoRevision) {
                    this._setCloseGoState(previous);
                    console.error(`${T.closeGo}: ${error.message}`);
                }
            } finally {
                if (this._closeGoToggleProcess === source)
                    this._closeGoToggleProcess = null;
                this._setCloseGoBusy(false);
                if (successful && !this._stopped && !this._closeGoVerifyTimeoutId) {
                    this._closeGoVerifyTimeoutId = GLib.timeout_add(
                        GLib.PRIORITY_DEFAULT,
                        1500,
                        () => {
                            this._closeGoVerifyTimeoutId = 0;
                            this._refreshCloseGo();
                            return GLib.SOURCE_REMOVE;
                        }
                    );
                }
            }
        });
    }

    _setBar(bar, displayedValue, usedValue) {
        bar.value = typeof displayedValue === 'number' && Number.isFinite(displayedValue)
            ? Math.max(0, Math.min(100, displayedValue))
            : 0;
        this._setTone(bar.fill, usedValue);
        this._resizeBar(bar, true);
    }

    _resizeBar(bar, animate) {
        const trackWidth = bar.track.get_width();
        if (trackWidth <= 0)
            return;
        const height = bar.track.get_height();
        const target = bar.value > 0
            ? Math.max(height, trackWidth * bar.value / 100)
            : 0;
        bar.fill.remove_all_transitions();
        if (animate) {
            bar.fill.ease({
                width: target,
                duration: BAR_DURATION,
                mode: Clutter.AnimationMode.EASE_OUT_CUBIC,
            });
        } else {
            bar.fill.set_width(target);
        }
    }

    _queueBarResize() {
        if (this._barResizeIdleId || this._stopped)
            return;
        this._barResizeIdleId = GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, () => {
            this._barResizeIdleId = 0;
            if (!this._stopped) {
                for (const bar of this._bars)
                    this._resizeBar(bar, false);
            }
            return GLib.SOURCE_REMOVE;
        });
    }

    _updateService(name, usage, panel, menu, now) {
        const session = displayValue(usage.sesion, this._showFree);
        const week = displayValue(usage.semana, this._showFree);
        const opacity = usage.viejo === true ? STALE_OPACITY : 255;
        panel.label.text = formatPercent(session);
        panel.label.opacity = opacity;
        panel.initials.visible = usage.multiple === true;
        panel.initials.text = usage.iniciales ?? '';
        menu.title.text = usage.etiqueta ?? name;
        panel.actor.opacity = opacity;
        panel.numberBox.visible = !this._circleLayout;
        panel.actor.visible = this._circleLayout;
        panel.ringState.value = session;
        this._setPanelNumberTone(panel.label, usage.sesion);
        this._setTone(panel.ring, usage.sesion);
        panel.ring.queue_repaint();

        menu.logo.visible = !this._circleLayout;
        menu.circle.visible = this._circleLayout;
        menu.indicator.opacity = opacity;
        menu.ringState.value = session;
        this._setTone(menu.ring, usage.sesion);
        menu.ring.queue_repaint();
        const expired = sessionExpired(usage);
        menu.status.text = expired ? T.sesionVencida : formatAge(usage.actualizado, usage.viejo, now);
        menu.login.visible = expired;
        menu.login.label = this._cuentas[name]?.cli === false ? T.instalar : T.iniciarSesionBoton;
        menu.percent.text = formatPercent(session);
        const displayed = {sesion: session, semana: week};
        for (const [label, valueKey] of LIMITS) {
            const limit = menu.limits[valueKey];
            limit.value.text = `${label} ${formatPercent(displayed[valueKey])}`;
            limit.reset.text = formatRemaining(usage[limit.resetKey], now);
            this._setBar(limit.bar, displayed[valueKey], usage[valueKey]);
        }
        menu.resets.visible = Number.isInteger(usage.reinicios);
        menu.resetsLabel.text = textoReinicios(usage.reinicios, usage.reinicios_vence);
        menu.resetsButton.visible = usage.reinicios > 0;
    }

    updateDisplay() {
        if (this._stopped)
            return;
        const now = GLib.DateTime.new_now_local().to_unix();
        this._syncServiceActors();
        for (const name of this._serviceOrder) {
            const service = this._services[name];
            this._updateService(name, this._data[name], service.panel, service.menu, now);
        }
        this._syncSegments();
    }

    _setRefreshing(refreshing) {
        this._refreshing = refreshing;
        if (!this._refreshButton || this._stopped)
            return;
        this._refreshButton.reactive = !refreshing;
        this._refreshButton.can_focus = !refreshing;
        this._refreshButton.opacity = refreshing ? 128 : 255;
    }

    refresh(force = false) {
        if (this._stopped)
            return;
        this._refreshCloseGo();
        if (this._refreshing) {
            this._forcePending ||= force;
            return;
        }
        this._setRefreshing(true);
        const executable = GLib.build_filenamev([
            GLib.get_home_dir(), '.local', 'bin', 'luse',
        ]);
        const argumentsList = [executable, '--json'];
        if (force)
            argumentsList.push('--forzar');
        try {
            this._process = Gio.Subprocess.new(
                argumentsList,
                Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_PIPE
            );
        } catch (error) {
            this._setRefreshing(false);
            console.error(`${T.cabecera}: ${error.message}`);
            return;
        }
        this._process.communicate_utf8_async(null, this._cancellable, (source, result) => {
            try {
                const [, stdout, stderr] = source.communicate_utf8_finish(result);
                if (!source.get_successful())
                    throw new Error(stderr.trim() || T.procesoTermino('luse', source.get_exit_status()));
                const data = JSON.parse(stdout);
                if (!this._stopped) {
                    this._setData(data);
                    this.updateDisplay();
                }
            } catch (error) {
                if (!this._stopped)
                    console.error(`${T.cabecera}: ${error.message}`);
            } finally {
                if (this._process === source)
                    this._process = null;
                this._setRefreshing(false);
                if (this._forcePending && !this._stopped) {
                    this._forcePending = false;
                    this.refresh(true);
                }
            }
        });
    }

    stop() {
        this._stopped = true;
        this._forcePending = false;
        this._cancellable.cancel();
        this._process?.force_exit();
        this._process = null;
        this._closeGoStatusProcess?.force_exit();
        this._closeGoStatusProcess = null;
        this._closeGoToggleProcess?.force_exit();
        this._closeGoToggleProcess = null;
        if (this._closeGoVerifyTimeoutId) {
            GLib.Source.remove(this._closeGoVerifyTimeoutId);
            this._closeGoVerifyTimeoutId = 0;
        }
        if (this._renovarTimeoutId) {
            GLib.Source.remove(this._renovarTimeoutId);
            this._renovarTimeoutId = 0;
        }
        if (this._resetTimeoutId) {
            GLib.Source.remove(this._resetTimeoutId);
            this._resetTimeoutId = 0;
        }
        if (this._loginTimeoutId) {
            GLib.Source.remove(this._loginTimeoutId);
            this._loginTimeoutId = 0;
        }
        if (this._agregarTimeoutId) {
            GLib.Source.remove(this._agregarTimeoutId);
            this._agregarTimeoutId = 0;
        }
        if (this._pruebaTimeoutId) {
            GLib.Source.remove(this._pruebaTimeoutId);
            this._pruebaTimeoutId = 0;
        }
        if (this._copiadoTimeoutId) {
            GLib.Source.remove(this._copiadoTimeoutId);
            this._copiadoTimeoutId = 0;
        }
        this._stopSampling();
        this._gpuProcess?.force_exit();
        this._gpuProcess = null;
        for (const process of this._extraProcesses)
            process.force_exit();
        this._extraProcesses.clear();
        if (this._barResizeIdleId) {
            GLib.Source.remove(this._barResizeIdleId);
            this._barResizeIdleId = 0;
        }
        for (const [object, signalId] of this._signals.splice(0).reverse()) {
            try {
                object.disconnect(signalId);
            } catch (_error) {
            }
        }
    }
});

export default class LuseExtension extends Extension {
    enable() {
        this._indicator = new UsageIndicator(this.metadata?.['version-name'] ?? '');
        Main.panel.addToStatusArea(this.uuid, this._indicator);
        this._indicator.refresh();
        this._refreshTimeoutId = GLib.timeout_add_seconds(
            GLib.PRIORITY_DEFAULT,
            REFRESH_SECONDS,
            () => {
                this._indicator?.refresh();
                return GLib.SOURCE_CONTINUE;
            }
        );
        this._clockTimeoutId = GLib.timeout_add_seconds(
            GLib.PRIORITY_DEFAULT,
            CLOCK_SECONDS,
            () => {
                this._indicator?.updateDisplay();
                return GLib.SOURCE_CONTINUE;
            }
        );
    }

    disable() {
        for (const timeoutName of ['_refreshTimeoutId', '_clockTimeoutId']) {
            if (this[timeoutName]) {
                GLib.Source.remove(this[timeoutName]);
                this[timeoutName] = null;
            }
        }
        this._indicator?.stop();
        this._indicator?.destroy();
        this._indicator = null;
    }
}
