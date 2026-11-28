import Cairo from 'cairo';
import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import GObject from 'gi://GObject';
import Pango from 'gi://Pango';
import St from 'gi://St';

import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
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
const TONE_CLASSES = ['ai-uso-accent', 'ai-uso-warning', 'ai-uso-critical'];
const TEXTOS = {
    es: {
        cabecera: 'Uso de IA',
        ahora: 'Ahora',
        haceMinutos: minutes => `Hace ${minutes} min`,
        sinConexion: 'Sin conexión',
        sinDatos: 'Sin datos',
        sesion: 'Sesión',
        semana: 'Semana',
        usado: 'usado',
        libre: 'libre',
        usadoTitulo: 'Usado',
        libreTitulo: 'Libre',
        numero: 'Número',
        circulo: 'Círculo',
        claude: 'Claude',
        codex: 'Codex',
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
    },
    en: {
        cabecera: 'AI usage',
        ahora: 'Now',
        haceMinutos: minutes => `${minutes} min ago`,
        sinConexion: 'Offline',
        sinDatos: 'No data',
        sesion: 'Session',
        semana: 'Week',
        usado: 'used',
        libre: 'left',
        usadoTitulo: 'Used',
        libreTitulo: 'Left',
        numero: 'Number',
        circulo: 'Ring',
        claude: 'Claude',
        codex: 'Codex',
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
    },
};
const T = TEXTOS[GLib.get_language_names()[0]?.startsWith('es') ? 'es' : 'en'];
const LIMITS = [
    [T.sesion, 'sesion', 'reinicio'],
    [T.semana, 'semana', 'reinicio_semana'],
];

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

function toneClass(value) {
    if (typeof value !== 'number' || !Number.isFinite(value))
        return 'ai-uso-accent';
    if (value >= 95)
        return 'ai-uso-critical';
    if (value >= 80)
        return 'ai-uso-warning';
    return 'ai-uso-accent';
}

const UsageIndicator = GObject.registerClass(
class UsageIndicator extends PanelMenu.Button {
    _init() {
        super._init(0.0, T.cabecera);
        this._refreshing = false;
        this._forcePending = false;
        this._stopped = false;
        this._menuBackground = null;
        this._process = null;
        this._closeGoStatusProcess = null;
        this._closeGoToggleProcess = null;
        this._closeGoRevision = 0;
        this._closeGoVerifyTimeoutId = 0;
        this._barResizeIdleId = 0;
        this._bars = [];
        this._cancellable = new Gio.Cancellable();
        this._signals = [];
        this._data = {};
        this._serviceOrder = [];
        this._configDirectory = Gio.File.new_for_path(GLib.build_filenamev([
            GLib.get_user_config_dir(),
            'ai-uso',
        ]));
        this._configFile = this._configDirectory.get_child('gnome.json');

        this._showFree = false;
        this._circleLayout = false;
        this._closeGo = false;
        this._loadPreferences();
        const claudeIcon = new Gio.FileIcon({
            file: Gio.File.new_for_path(GLib.build_filenamev([
                GLib.get_user_data_dir(), 'ai-uso', 'iconos', 'claude-symbolic.svg',
            ])),
        });
        const codexIcon = new Gio.FileIcon({
            file: Gio.File.new_for_path(GLib.build_filenamev([
                GLib.get_user_data_dir(), 'ai-uso', 'iconos', 'codex-symbolic.svg',
            ])),
        });
        const closeGoIcon = new Gio.FileIcon({
            file: Gio.File.new_for_path(GLib.build_filenamev([
                GLib.get_user_data_dir(), 'ai-uso', 'iconos', 'closego-symbolic.svg',
            ])),
        });

        this._claude = this._createPanelService(claudeIcon);
        this._codex = this._createPanelService(codexIcon);
        this._panelBox = new St.BoxLayout({style_class: 'ai-uso-panel'});
        this._closeGoPanelIcon = new St.Icon({
            gicon: closeGoIcon,
            icon_size: PANEL_LOGO_SIZE,
            y_align: Clutter.ActorAlign.CENTER,
            visible: false,
        });
        this._panelEmpty = new St.Label({
            text: '–',
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'ai-uso-panel-empty',
            opacity: 128,
        });
        this._panelBox.add_child(this._closeGoPanelIcon);
        this._panelBox.add_child(this._panelEmpty);
        this._panelBox.add_child(this._claude.box);
        this._panelBox.add_child(this._codex.box);
        this.add_child(this._panelBox);

        this.menu.box.add_style_class_name('ai-uso-menu');
        this._createHeader();
        this._claudeMenu = this._createServiceMenu(T.claude, claudeIcon);
        this._codexMenu = this._createServiceMenu(T.codex, codexIcon);
        this._services = {
            Claude: {panel: this._claude, menu: this._claudeMenu},
            Codex: {panel: this._codex, menu: this._codexMenu},
        };
        this._createEmptyState();
        this._createCloseGo(closeGoIcon);
        this._createFooter();
        this._connect(this.menu, 'open-state-changed', (_menu, isOpen) => {
            if (!isOpen)
                return;
            this._readMenuBackground();
            this._syncSegments();
            this.updateDisplay();
            this._refreshCloseGo();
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
                this.updateDisplay();
            } catch (error) {
                if (!error.matches?.(Gio.IOErrorEnum, Gio.IOErrorEnum.NOT_FOUND) &&
                    !error.matches?.(Gio.IOErrorEnum, Gio.IOErrorEnum.CANCELLED))
                    console.error(`${T.cabecera}: ${error.message}`);
            }
        });
    }

    _savePreferences() {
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
            }, null, 2)}\n`;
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
                    }
                }
            );
        } catch (error) {
            console.error(`${T.cabecera}: ${error.message}`);
        }
    }

    _createStaticItem(styleClass) {
        const item = new PopupMenu.PopupBaseMenuItem({
            reactive: false,
            can_focus: false,
        });
        item.add_style_class_name('ai-uso-static-item');
        item.add_style_class_name(styleClass);
        this.menu.addMenuItem(item);
        return item;
    }

    _createHeader() {
        const item = this._createStaticItem('ai-uso-header-item');
        const row = new St.BoxLayout({x_expand: true, style_class: 'ai-uso-header'});
        const title = new St.Label({
            text: T.cabecera,
            x_expand: true,
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'ai-uso-title',
        });
        this._refreshButton = new St.Button({
            can_focus: true,
            reactive: true,
            accessible_name: T.actualizar,
            style_class: 'ai-uso-icon-button',
            child: new St.Icon({icon_name: 'view-refresh-symbolic', icon_size: 16}),
        });
        this._connect(this._refreshButton, 'clicked', () => this.refresh(true));
        row.add_child(title);
        row.add_child(this._refreshButton);
        item.add_child(row);
    }

    _createPanelService(gicon) {
        const icon = new St.Icon({gicon, icon_size: PANEL_LOGO_SIZE});
        const label = new St.Label({
            text: '–',
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'ai-uso-panel-value',
        });
        const numberBox = new St.BoxLayout({style_class: 'ai-uso-number'});
        numberBox.add_child(icon);
        numberBox.add_child(label);
        const circle = this._createCircle(gicon, PANEL_RING_SIZE);
        const box = new St.BoxLayout({style_class: 'ai-uso-panel-service'});
        box.add_child(numberBox);
        box.add_child(circle.actor);
        return {box, numberBox, label, ...circle};
    }

    _createCircle(gicon, size) {
        const ring = new St.DrawingArea({style_class: 'ai-uso-ring ai-uso-accent'});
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
            style_class: 'ai-uso-circle',
        });
        actor.set_size(size, size);
        actor.add_child(ring);
        actor.add_child(icon);
        return {actor, ring, ringState};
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
        const item = this._createStaticItem('ai-uso-service-item');
        const content = new St.BoxLayout({
            vertical: true,
            x_expand: true,
            style_class: 'ai-uso-service-content',
        });
        const top = new St.BoxLayout({x_expand: true, style_class: 'ai-uso-service-top'});
        const logo = new St.Icon({
            gicon,
            icon_size: MENU_INDICATOR_SIZE,
            y_align: Clutter.ActorAlign.CENTER,
        });
        const circle = this._createCircle(gicon, MENU_INDICATOR_SIZE);
        const indicator = new St.Widget({
            layout_manager: new Clutter.BinLayout(),
            style_class: 'ai-uso-menu-indicator',
        });
        indicator.set_size(MENU_INDICATOR_SIZE, MENU_INDICATOR_SIZE);
        indicator.add_child(logo);
        indicator.add_child(circle.actor);

        const identity = new St.BoxLayout({
            vertical: true,
            x_expand: true,
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'ai-uso-identity',
        });
        identity.add_child(new St.Label({text: name, style_class: 'ai-uso-service-name'}));
        const status = new St.Label({text: T.sinDatos, style_class: 'ai-uso-status'});
        status.opacity = 178;
        identity.add_child(status);
        const percent = new St.Label({
            text: '–',
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'ai-uso-menu-percent',
        });
        top.add_child(indicator);
        top.add_child(identity);
        top.add_child(percent);
        content.add_child(top);

        const limits = {};
        for (const [label, valueKey, resetKey] of LIMITS) {
            const limit = this._createLimit(label);
            limits[valueKey] = {...limit, resetKey};
            content.add_child(limit.actor);
        }
        item.add_child(content);
        return {
            item,
            indicator,
            logo,
            circle: circle.actor,
            ring: circle.ring,
            ringState: circle.ringState,
            status,
            percent,
            limits,
        };
    }

    _createEmptyState() {
        this._emptyItem = this._createStaticItem('ai-uso-empty-item');
        const label = new St.Label({
            text: T.iniciarSesion,
            x_expand: true,
            style_class: 'ai-uso-empty-label',
        });
        label.clutter_text.line_wrap = true;
        label.opacity = 178;
        this._emptyItem.add_child(label);
    }

    _createLimit(label) {
        const actor = new St.BoxLayout({
            vertical: true,
            x_expand: true,
            style_class: 'ai-uso-limit',
        });
        const labels = new St.BoxLayout({x_expand: true});
        const value = new St.Label({
            text: `${label} –`,
            x_expand: true,
            style_class: 'ai-uso-limit-value',
        });
        const reset = new St.Label({
            text: '',
            x_align: Clutter.ActorAlign.END,
            style_class: 'ai-uso-limit-reset',
        });
        reset.opacity = 178;
        labels.add_child(value);
        labels.add_child(reset);
        const track = new St.Widget({
            layout_manager: new Clutter.BinLayout(),
            x_expand: true,
            style_class: 'ai-uso-bar',
        });
        const background = new St.DrawingArea({x_expand: true, y_expand: true});
        const fill = new St.Widget({
            x_align: Clutter.ActorAlign.START,
            y_align: Clutter.ActorAlign.FILL,
            style_class: 'ai-uso-bar-fill ai-uso-accent',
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

    _createFooter() {
        const item = this._createStaticItem('ai-uso-footer-item');
        const row = new St.BoxLayout({x_expand: true, style_class: 'ai-uso-footer'});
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
        row.add_child(this._usageSegment.actor);
        row.add_child(new St.Widget({x_expand: true}));
        row.add_child(this._layoutSegment.actor);
        item.add_child(row);
    }

    _createCloseGo(gicon) {
        const item = this._createStaticItem('ai-uso-close-go-item');
        const row = new St.BoxLayout({x_expand: true, style_class: 'ai-uso-close-go'});
        const iconSlot = new St.Widget({
            layout_manager: new Clutter.BinLayout(),
        });
        iconSlot.set_size(MENU_INDICATOR_SIZE, MENU_INDICATOR_SIZE);
        this._closeGoMenuIcon = new St.Icon({
            gicon,
            icon_size: PANEL_LOGO_SIZE,
            x_align: Clutter.ActorAlign.CENTER,
            y_align: Clutter.ActorAlign.CENTER,
        });
        iconSlot.add_child(this._closeGoMenuIcon);

        const identity = new St.BoxLayout({
            vertical: true,
            x_expand: true,
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'ai-uso-identity',
        });
        identity.add_child(new St.Label({
            text: T.closeGo,
            style_class: 'ai-uso-close-go-title',
        }));
        const subtitle = new St.Label({
            text: T.closeGoDescripcion,
            x_expand: true,
            style_class: 'ai-uso-close-go-subtitle',
        });
        subtitle.clutter_text.ellipsize = Pango.EllipsizeMode.END;
        subtitle.opacity = 178;
        identity.add_child(subtitle);

        this._closeGoSwitch = new PopupMenu.Switch(false);
        this._closeGoSwitch.reactive = false;
        this._closeGoButton = new St.Button({
            can_focus: true,
            reactive: true,
            accessible_name: T.activarCloseGo,
            y_align: Clutter.ActorAlign.CENTER,
            style_class: 'ai-uso-switch-button',
            child: this._closeGoSwitch,
        });
        this._connect(this._closeGoButton, 'clicked', () => {
            this._toggleCloseGo(!this._closeGo);
        });
        row.add_child(iconSlot);
        row.add_child(identity);
        row.add_child(this._closeGoButton);
        item.add_child(row);
    }

    _createSegmented(labels, callback) {
        const actor = new St.Widget({
            layout_manager: new Clutter.BinLayout(),
            style_class: 'ai-uso-segmented',
        });
        const background = new St.DrawingArea({x_expand: true, y_expand: true});
        const buttons = new St.BoxLayout({style_class: 'ai-uso-segmented-buttons'});
        const segment = {actor, buttons: []};
        this._connect(background, 'repaint', area => this._drawTrack(area));
        for (const [index, label] of labels.entries()) {
            const button = new St.Button({
                label,
                can_focus: true,
                reactive: true,
                style_class: 'ai-uso-segment-button',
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
    }

    _setSegment(segment, active) {
        for (const [index, button] of segment.buttons.entries()) {
            const isActive = index === active;
            button.set_style_class_name(
                `ai-uso-segment-button ${isActive ? 'ai-uso-segment-button-active' : 'ai-uso-segment-button-inactive'}`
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
        actor.remove_style_class_name('ai-uso-warning');
        actor.remove_style_class_name('ai-uso-critical');
        if (typeof value === 'number' && Number.isFinite(value) && value >= 80)
            actor.add_style_class_name(value >= 95 ? 'ai-uso-critical' : 'ai-uso-warning');
    }

    _setData(data) {
        const nextData = {};
        const serviceOrder = [];
        if (data && typeof data === 'object' && !Array.isArray(data)) {
            for (const [name, usage] of Object.entries(data)) {
                const serviceName = Object.keys(this._services)
                    .find(candidate => candidate.toLowerCase() === name.toLowerCase());
                if (!serviceName || serviceOrder.includes(serviceName))
                    continue;
                nextData[serviceName] = usage && typeof usage === 'object' ? usage : {};
                serviceOrder.push(serviceName);
            }
        }
        this._data = nextData;
        this._serviceOrder = serviceOrder;
    }

    _syncServiceActors() {
        const visibleServices = new Set(this._serviceOrder);
        for (const [name, service] of Object.entries(this._services)) {
            const visible = visibleServices.has(name);
            service.panel.box.visible = visible;
            service.menu.item.visible = visible;
        }

        const empty = this._serviceOrder.length === 0;
        this._emptyItem.visible = empty;
        this._panelEmpty.visible = empty && !this._closeGo;
        for (const [index, name] of this._serviceOrder.entries()) {
            const service = this._services[name];
            this._panelBox.set_child_at_index(service.panel.box, index + 2);
            this.menu.box.set_child_at_index(service.menu.item, index + 1);
        }
        if (empty)
            this.menu.box.set_child_at_index(this._emptyItem, 1);
    }

    _setCloseGoState(active) {
        this._closeGo = active;
        this._closeGoPanelIcon.visible = active;
        this._panelEmpty.visible = this._serviceOrder.length === 0 && !active;
        this._closeGoSwitch.state = active;
        this._closeGoButton.accessible_name = active
            ? T.desactivarCloseGo
            : T.activarCloseGo;
        this._closeGoMenuIcon.remove_style_class_name('ai-uso-accent');
        if (active)
            this._closeGoMenuIcon.add_style_class_name('ai-uso-accent');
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

    _updateService(usage, panel, menu, now) {
        const session = displayValue(usage.sesion, this._showFree);
        const week = displayValue(usage.semana, this._showFree);
        const opacity = usage.viejo === true ? STALE_OPACITY : 255;
        panel.label.text = formatPercent(session);
        panel.label.opacity = opacity;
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
        menu.status.text = formatAge(usage.actualizado, usage.viejo, now);
        menu.percent.text = formatPercent(session);
        const displayed = {sesion: session, semana: week};
        for (const [label, valueKey] of LIMITS) {
            const limit = menu.limits[valueKey];
            limit.value.text = `${label} ${formatPercent(displayed[valueKey])}`;
            limit.reset.text = formatRemaining(usage[limit.resetKey], now);
            this._setBar(limit.bar, displayed[valueKey], usage[valueKey]);
        }
    }

    updateDisplay() {
        if (this._stopped)
            return;
        const now = GLib.DateTime.new_now_local().to_unix();
        this._syncServiceActors();
        for (const name of this._serviceOrder) {
            const service = this._services[name];
            this._updateService(this._data[name], service.panel, service.menu, now);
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
            GLib.get_home_dir(), '.local', 'bin', 'ai-uso',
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
                    throw new Error(stderr.trim() || T.procesoTermino('ai-uso', source.get_exit_status()));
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

export default class AiUsoExtension extends Extension {
    enable() {
        this._indicator = new UsageIndicator();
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
