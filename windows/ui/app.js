const {invoke} = window.__TAURI__.core;
const {listen} = window.__TAURI__.event;

const es = (navigator.language || '').startsWith('es');
const mac = /Mac OS X/.test(navigator.userAgent);
const TEXTOS = es ? {
    cabecera: 'LUSE', configuracion: 'Configuración', sesion: 'Sesión', semana: 'Semana',
    restablecer: 'Restablecer', confirmar: 'Confirmar', restablecerAyuda: 'Si algo deja de funcionar, vuelve a empezar desde cero.',
    restablecerAviso: 'Se cierran todas las sesiones de Claude y Codex de este equipo, se apagan Close & Go y el Fresh Start y todo vuelve a los valores de fábrica.',
    ahora: 'Ahora', hace: m => `Hace ${m} min`, sinConexion: 'Sin conexión', sinDatos: 'Sin datos', sesionVencida: 'Sesión vencida',
    resumen: 'Arranca tu cuota antes de trabajar', proximo: c => `Próximo: ${c}`, sinPendientes: 'Sin inicios pendientes',
    todoElDia: 'Todo el día', ventanas: 'Ventanas', hoy: 'hoy', manana: 'mañana', letras: ['L', 'M', 'X', 'J', 'V', 'S', 'D'],
    sinSesion: 'Sin sesión', cliNoInstalada: 'CLI no instalada', iniciarSesion: 'Iniciar sesión', instalar: 'Instalar',
    sinCli: (n, c) => `${n} no está instalado. Instálalo con: ${c}`, fallaSesion: e => `No se pudo abrir el inicio de sesión: ${e}`,
    fallaTerminal: e => `No se pudo abrir la terminal: ${e}`,
    copiar: 'Copiar', copiado: 'Copiado', probar: 'Probar', anadirCuenta: 'Añadir cuenta',
    arrastrar: 'Arrastrar para ordenar', mostrarBarra: 'Mostrar en la barra', ocultarBarra: 'Ocultar de la barra', cambiarNombre: 'Cambiar nombre',
    reinicios: n => !n ? 'Sin reinicios disponibles' : `${n} ${n === 1 ? 'reinicio disponible' : 'reinicios disponibles'}`, aplicar: 'Aplicar', vence: f => `, vence el ${f}`,
    masOpciones: 'Más opciones', abrirTerminal: 'Abrir en terminal', usarEquipo: 'Usar en este equipo', seUsaEquipo: 'Se usa en este equipo', quitar: 'Cerrar sesión y quitar',
    quitarPregunta: '¿Cerrar sesión y quitar la cuenta?', quitarBoton: 'Quitar', cancelar: 'Cancelar',
    informacion: 'Información', version: v => `Versión ${v}`, activo: 'Activo', apagado: 'Apagado', activos: 'Activos', apagados: 'Apagados',
    si: 'Sí', no: 'No', noDisponible: 'No disponible', sinTapa: 'Tu equipo no tiene tapa', avisosCelular: 'Avisos al celular',
    inicioWindows: 'Iniciar con Windows', comandoLuse: 'Comando luse', instalado: 'Instalado', noInstalado: 'No instalado',
    escribeLuse: 'Escribe luse en la terminal', reinstalar: 'Reinstala LUSE para agregarlo', cuentasActivas: 'Cuentas activas',
    deTotal: (a, t) => `${a} de ${t}`, notaNtfy: 'Instala ntfy para recibir avisos en tu celular.',
    copiarInforme: 'Copiar informe', informacionErrores: 'Información: hay errores nuevos',
    actualizarA: v => `Actualizar a ${v}`, actualizando: 'Actualizando…', informacionVersion: 'Información: hay una versión nueva',
    notaQr: 'Escanéalo para ver el tema en el celular. Luego, en la app ntfy, toca + y suscríbete a ese tema.',
} : {
    cabecera: 'LUSE', configuracion: 'Settings', sesion: 'Session', semana: 'Week',
    restablecer: 'Reset', confirmar: 'Confirm', restablecerAyuda: 'If something stops working, start over from scratch.',
    restablecerAviso: 'Every Claude and Codex session on this computer is signed out, Close & Go and Fresh Start turn off and everything returns to defaults.',
    ahora: 'Now', hace: m => `${m} min ago`, sinConexion: 'Offline', sinDatos: 'No data', sesionVencida: 'Session expired',
    resumen: 'Start your quota before work', proximo: c => `Next: ${c}`, sinPendientes: 'Nothing scheduled',
    todoElDia: 'All day', ventanas: 'Windows', hoy: 'today', manana: 'tomorrow', letras: ['M', 'T', 'W', 'T', 'F', 'S', 'S'],
    sinSesion: 'Signed out', cliNoInstalada: 'CLI not installed', iniciarSesion: 'Sign in', instalar: 'Install',
    sinCli: (n, c) => `${n} is not installed. Install it with: ${c}`, fallaSesion: e => `Couldn't open sign-in: ${e}`,
    fallaTerminal: e => `Couldn't open the terminal: ${e}`,
    copiar: 'Copy', copiado: 'Copied', probar: 'Test', anadirCuenta: 'Add account',
    arrastrar: 'Drag to reorder', mostrarBarra: 'Show in panel', ocultarBarra: 'Hide from panel', cambiarNombre: 'Rename',
    reinicios: n => !n ? 'No resets available' : `${n} ${n === 1 ? 'reset available' : 'resets available'}`, aplicar: 'Apply', vence: f => `, expires ${f}`,
    masOpciones: 'More options', abrirTerminal: 'Open in terminal', usarEquipo: 'Use on this computer', seUsaEquipo: 'Used on this computer', quitar: 'Sign out and remove',
    quitarPregunta: 'Sign out and remove this account?', quitarBoton: 'Remove', cancelar: 'Cancel',
    informacion: 'About', version: v => `Version ${v}`, activo: 'On', apagado: 'Off', activos: 'On', apagados: 'Off',
    si: 'Yes', no: 'No', noDisponible: 'Not available', sinTapa: 'Your computer has no lid', avisosCelular: 'Phone alerts',
    inicioWindows: 'Start with Windows', comandoLuse: 'luse command', instalado: 'Installed', noInstalado: 'Not installed',
    escribeLuse: 'Type luse in the terminal', reinstalar: 'Reinstall LUSE to add it', cuentasActivas: 'Active accounts',
    deTotal: (a, t) => `${a} of ${t}`, notaNtfy: 'Install ntfy to receive alerts on your phone.',
    copiarInforme: 'Copy report', informacionErrores: 'Information: new errors',
    actualizarA: v => `Update to ${v}`, actualizando: 'Updating…', informacionVersion: 'Information: a new version is available',
    notaQr: 'Scan to view the topic on your phone. Then, in ntfy, tap + and subscribe to that topic.',
};
const ETIQUETAS_EN = {
    closeGoDescripcion: 'Keep working with the lid closed', autoInicio: 'Fresh Start', sistema: 'System',
    apariencia: 'Appearance', mostrar: 'Show', recursos: 'Resources', usado: 'Used', libre: 'Left', inicioWindows: 'Start with Windows',
    explicacion: 'Sends a tiny message when each window opens so your quota resets sooner.', cuentas: 'Accounts',
    desde: 'From', hasta: 'Until', dias: 'Days',
    restablecer: 'Reset', restablecerAyuda: 'If something stops working, start over from scratch.',
    servicios: 'Accounts', anadirCuenta: 'Add account', panel: 'Tray', numero: 'Number', circulo: 'Circle',
    avisos: 'Alerts', avisosCelular: 'Phone alerts', avisosNtfy: 'With the free ntfy app', tema: 'Topic', copiar: 'Copy', probar: 'Test',
    funciones: 'Features', creditos: 'Credits', creador: 'Creator of LUSE', portafolio: 'Portfolio',
    avisarAl: 'Alert at', avisarDe: 'Alert me about',
    registro: 'Error log', sinErrores: 'No errors logged', borrar: 'Clear', copiarInforme: 'Copy report',
};
const EVENTOS = es
    ? [['estado', 'Cambios'], ['fresh', 'Inicios'], ['fallo', 'Fallos'], ['uso', 'Uso'], ['listo', 'Listo'], ['sesion', 'Sesión']]
    : [['estado', 'Changes'], ['fresh', 'Starts'], ['fallo', 'Failures'], ['uso', 'Usage'], ['listo', 'Ready'], ['sesion', 'Session']];
const PESTANAS = ['general', 'fresh', 'avisos'];

const $ = id => document.getElementById(id);
const estado = {datos: {}, renovar: {}, avisos: {}, prefs: {}, closeGo: false, logos: {}, pagina: 'principal', cuentas: {}, info: {}, errores: []};

function registrarError(origen, error) {
    const mensaje = error?.stack || error?.message || String(error ?? '');
    invoke('registrar_error', {origen, mensaje}).then(cargarErrores).catch(() => {});
}
window.addEventListener('error', e => registrarError('interfaz', e.error || e.message));
window.addEventListener('unhandledrejection', e => registrarError('interfaz', e.reason));
let editandoCuenta = null;

const hora = h => `${String(h % 24).padStart(2, '0')}:00`;
const reloj = ts => new Date(ts * 1000).toLocaleTimeString(navigator.language, {hour: '2-digit', minute: '2-digit', hour12: false});
const finito = v => typeof v === 'number' && Number.isFinite(v);

function cuando(ts) {
    if (!finito(ts))
        return '';
    const dia = d => new Date(d).setHours(0, 0, 0, 0);
    const dias = Math.round((dia(ts * 1000) - dia(Date.now())) / 86400000);
    const etiqueta = dias === 0 ? TEXTOS.hoy : dias === 1 ? TEXTOS.manana
        : new Date(ts * 1000).toLocaleDateString(navigator.language, {weekday: 'short'});
    return `${etiqueta} ${reloj(ts)}`;
}

function falta(ts) {
    if (!finito(ts))
        return '';
    const m = Math.max(0, Math.round((ts - Date.now() / 1000) / 60));
    const d = Math.floor(m / 1440), h = Math.floor(m % 1440 / 60);
    const relativo = d > 0 ? `${d} d ${h} h` : h > 0 ? `${h} h ${m % 60} min` : `${m} min`;
    return `${relativo} · ${d > 0 ? cuando(ts) : reloj(ts)}`;
}

const bytes = b => !finito(b) ? '–' : b >= 1073741824 ? `${(b / 1073741824).toFixed(1)} GB` : `${Math.round(b / 1048576)} MB`;
const memoria = (u, t) => !finito(u) || !finito(t) ? '–' : t >= 1073741824
    ? `${(u / 1073741824).toFixed(1)}/${(t / 1073741824).toFixed(1)} GB` : `${bytes(u)} / ${bytes(t)}`;
const carga = v => !finito(v) ? '–' : v === 0 ? '0%' : v > 0 && v < 0.01 ? '<0.01%' : `${v < 10 ? v.toFixed(v < 1 ? 2 : 1) : Math.round(v)}%`;
const valor = v => !finito(v) ? null : estado.prefs.libre ? 100 - v : v;
const pct = v => finito(valor(v)) ? `${Math.round(valor(v))}%` : '–';
const tono = v => !finito(v) ? '' : v >= 95 ? 'critico' : v >= 80 ? 'aviso' : '';
const multiples = servicio => Object.values(estado.cuentas).filter(cuenta => cuenta.activa && cuenta.servicio === servicio).length > 1;
const tituloCuenta = cuenta => multiples(cuenta.servicio) ? `${cuenta.servicio} · ${cuenta.iniciales}` : cuenta.servicio;

const vencida = d => (d.codigo === 401 || d.codigo === 403) && !(d.actualizado > (d.fallo ?? 0));

function hace(d) {
    if (vencida(d))
        return TEXTOS.sesionVencida;
    if (d.viejo)
        return TEXTOS.sinConexion;
    if (!finito(d.actualizado))
        return TEXTOS.sinDatos;
    const m = Math.round((Date.now() / 1000 - d.actualizado) / 60);
    return m < 1 ? TEXTOS.ahora : TEXTOS.hace(m);
}

function elemento(etiqueta, clase, texto) {
    const e = document.createElement(etiqueta);
    if (clase)
        e.className = clase;
    if (texto !== undefined)
        e.textContent = texto;
    return e;
}

const ICONOS_CUENTA = {
    ojo: '<svg viewBox="0 0 16 16"><path d="M1.5 8s2.4-4 6.5-4 6.5 4 6.5 4-2.4 4-6.5 4-6.5-4-6.5-4Z" /><circle cx="8" cy="8" r="2" /></svg>',
    oculto: '<svg viewBox="0 0 16 16"><path d="M2 2l12 12M6.6 4.2A7 7 0 0 1 8 4c4.1 0 6.5 4 6.5 4a11 11 0 0 1-1.7 2.1M9.5 11.8A7 7 0 0 1 8 12c-4.1 0-6.5-4-6.5-4a11 11 0 0 1 1.8-2.2" /></svg>',
    lapiz: '<svg viewBox="0 0 16 16"><path d="m3 11-.5 2.5L5 13l7.7-7.7-2-2L3 11Zm6.7-6.7 2 2" /></svg>',
    asa: '<svg viewBox="0 0 16 16"><circle cx="6" cy="4" r="1" /><circle cx="10" cy="4" r="1" /><circle cx="6" cy="8" r="1" /><circle cx="10" cy="8" r="1" /><circle cx="6" cy="12" r="1" /><circle cx="10" cy="12" r="1" /></svg>',
    mas: '<svg viewBox="0 0 16 16"><circle cx="8" cy="3.5" r="1" /><circle cx="8" cy="8" r="1" /><circle cx="8" cy="12.5" r="1" /></svg>',
    terminal: '<svg viewBox="0 0 16 16"><rect x="1.5" y="2.5" width="13" height="11" rx="2" /><path d="m4.5 6.5 2 1.5-2 1.5M8.5 10h3" /></svg>',
    equipo: '<svg viewBox="0 0 16 16"><rect x="3" y="3.5" width="10" height="7" rx="1.5" /><path d="M1.5 12.5h13" /></svg>',
    sesion: '<svg viewBox="0 0 16 16"><circle cx="8" cy="5.5" r="2.5" /><path d="M3 13.5c.8-2.3 2.7-3.5 5-3.5s4.2 1.2 5 3.5" /></svg>',
    salir: '<svg viewBox="0 0 16 16"><path d="M6.5 2.5h-3a1 1 0 0 0-1 1v9a1 1 0 0 0 1 1h3M10.5 5l3 3-3 3M13.5 8h-7" /></svg>',
};

let menuCuenta = null;
let confirmarCuenta = null;

function opcionMenu(icono, texto, accion, activa = true) {
    const boton = elemento('button', 'menu-opcion');
    boton.setAttribute('role', 'menuitem');
    boton.innerHTML = ICONOS_CUENTA[icono];
    boton.append(elemento('span', '', texto));
    boton.disabled = !activa;
    boton.onclick = () => {
        menuCuenta = null;
        accion();
    };
    return boton;
}

function arrastrarCuenta(evento, asa, nombre, origen) {
    if (evento.button !== 0)
        return;
    evento.preventDefault();
    asa.setPointerCapture(evento.pointerId);
    const filas = [...$('servicios-config').children];
    let destino = origen;
    filas[origen].classList.add('arrastrando');
    const marcar = () => filas.forEach((fila, i) => {
        const util = destino !== origen && destino !== origen + 1;
        fila.classList.toggle('soltar-antes', util && destino === i);
        fila.classList.toggle('soltar-despues', util && destino === filas.length && i === filas.length - 1);
    });
    const panel = asa.closest('.panel-ajustes');
    asa.onpointermove = e => {
        const caja = panel.getBoundingClientRect();
        panel.scrollTop += e.clientY < caja.top + 32 ? -12 : e.clientY > caja.bottom - 32 ? 12 : 0;
        destino = filas.filter(fila => {
            const caja = fila.getBoundingClientRect();
            return e.clientY > caja.top + caja.height / 2;
        }).length;
        marcar();
    };
    asa.onpointerup = asa.onpointercancel = () => {
        asa.onpointermove = asa.onpointerup = asa.onpointercancel = null;
        filas[origen].classList.remove('arrastrando');
        const final = destino > origen ? destino - 1 : destino;
        destino = origen;
        marcar();
        moverCuenta(nombre, final);
    };
}

function abrirMenuCuenta(nombre) {
    menuCuenta = menuCuenta === nombre ? null : nombre;
    confirmarCuenta = null;
    pintarServiciosConfiguracion();
    const menu = $('servicios-config').querySelector('.menu-cuenta');
    if (!menu)
        return;
    colocarMenu(menu);
    ajustarAlto();
    requestAnimationFrame(() => menu.querySelector('.menu-opcion:not(:disabled)')?.focus());
}

function colocarMenu(menu) {
    const fila = menu.parentElement.getBoundingClientRect();
    const alto = menu.offsetHeight;
    const arriba = fila.top + 40 + alto + 16 > altoMaximo() && fila.top - alto > 8;
    menu.classList.toggle('arriba', arriba);
    menu.style.top = `${arriba ? fila.top - alto : fila.top + 40}px`;
    menu.style.right = `${document.documentElement.clientWidth - fila.right}px`;
}

function cerrarMenuCuenta() {
    if (!menuCuenta)
        return;
    menuCuenta = null;
    pintarServiciosConfiguracion();
}

function pintarServicios() {
    const contenedor = $('servicios');
    const nombres = Object.keys(estado.cuentas).filter(nombre => estado.cuentas[nombre].activa && nombre in estado.datos);
    pintarAccesos();
    contenedor.replaceChildren(...nombres.map(nombre => {
        const d = estado.datos[nombre] || {};
        const tarjeta = elemento('div', `servicio${d.viejo ? ' viejo' : ''}`);
        const cabecera = elemento('div', 'servicio-cabecera');
        const logo = elemento('span', 'logo');
        logo.innerHTML = estado.logos[d.servicio] || '';
        const titulo = elemento('div', 'servicio-nombre');
        titulo.append(elemento('strong', '', d.multiple ? `${d.servicio} · ${d.iniciales}` : d.servicio));
        titulo.append(elemento('small', '', d.nombre ? `${d.nombre} · ${hace(d)}` : hace(d)));
        cabecera.append(logo, titulo);
        if (vencida(d)) {
            const cli = estado.cuentas[nombre]?.cli !== false;
            const boton = elemento('button', 'chip acceso-boton', cli ? TEXTOS.iniciarSesion : TEXTOS.instalar);
            boton.onclick = () => cli ? iniciarSesion(nombre) : invoke('instalar', {servicio: d.servicio});
            cabecera.append(boton);
        }
        cabecera.append(elemento('span', 'porcentaje', pct(d.sesion)));
        tarjeta.append(cabecera);
        for (const [etiqueta, clave, reinicio] of [[TEXTOS.sesion, 'sesion', 'reinicio'], [TEXTOS.semana, 'semana', 'reinicio_semana']]) {
            const limite = elemento('div', 'limite');
            const texto = elemento('div', 'limite-texto');
            texto.append(elemento('span', '', `${etiqueta}  ${pct(d[clave])}`), elemento('small', '', falta(d[reinicio])));
            const barra = elemento('div', 'barra');
            const relleno = elemento('i', tono(d[clave]));
            relleno.style.width = `${Math.max(0, Math.min(100, valor(d[clave]) ?? 0))}%`;
            barra.append(relleno);
            limite.append(texto, barra);
            tarjeta.append(limite);
        }
        if (Number.isInteger(d.reinicios)) {
            const fila = elemento('div', 'reinicios');
            const vence = d.reinicios > 0 && d.reinicios_vence
                ? TEXTOS.vence(new Date(d.reinicios_vence * 1000).toLocaleDateString(navigator.language, {day: 'numeric', month: 'short'})) : '';
            fila.append(elemento('span', '', TEXTOS.reinicios(d.reinicios) + vence));
            if (d.reinicios > 0) {
                const aplicar = elemento('button', 'chip', TEXTOS.aplicar);
                aplicar.onclick = () => invoke('abrir', {destino: d.servicio === 'Claude' ? 'reinicios-claude' : 'reinicios'});
                fila.append(aplicar);
            }
            tarjeta.append(fila);
        }
        return tarjeta;
    }));
    ajustarAlto();
}

function pintarAccesos() {
    const faltan = Object.entries(estado.cuentas).filter(([n, c]) => c.activa && !c.sesion && !(n in estado.datos));
    const conDatos = Object.keys(estado.datos).some(nombre => estado.cuentas[nombre]?.activa !== false);
    $('vacio').hidden = conDatos || faltan.length > 0;
    $('accesos').replaceChildren(...faltan.map(([nombre, c]) => {
        const fila = elemento('div', 'servicio-cabecera acceso');
        const logo = elemento('span', 'logo');
        logo.innerHTML = estado.logos[c.servicio] || '';
        const titulo = elemento('div', 'servicio-nombre');
        titulo.append(elemento('strong', '', tituloCuenta(c)), elemento('small', '', c.nombre || (c.cli ? TEXTOS.sinSesion : TEXTOS.cliNoInstalada)));
        const boton = elemento('button', 'chip', c.cli ? TEXTOS.iniciarSesion : TEXTOS.instalar);
        boton.onclick = () => c.cli ? iniciarSesion(nombre) : invoke('instalar', {servicio: c.servicio});
        fila.append(logo, titulo, boton);
        return fila;
    }));
    ajustarAlto();
}

async function cargarCuentas() {
    estado.cuentas = await invoke('cuentas');
    pintarServiciosConfiguracion();
    if (Object.entries(estado.cuentas).some(([n, c]) => c.activa && c.sesion && !(n in estado.datos)))
        refrescar(true);
    pintarAccesos();
}

const INSTALAR = {Claude: 'irm https://claude.ai/install.ps1 | iex', Codex: 'npm install -g @openai/codex'};
let revisando = 0;
let ocultarError = 0;
function mostrarError(texto) {
    registrarError('interfaz', texto);
    $('error-sesion').textContent = texto;
    $('error-sesion').hidden = false;
    ajustarAlto();
    clearTimeout(ocultarError);
    ocultarError = setTimeout(() => {
        $('error-sesion').hidden = true;
        ajustarAlto();
    }, 15000);
}

async function iniciarSesion(nombre) {
    const cuenta = estado.cuentas[nombre] || {};
    try {
        await invoke('iniciar_sesion', {id: nombre});
    } catch (error) {
        mostrarError(String(error) === 'cli' ? TEXTOS.sinCli(cuenta.servicio || nombre, INSTALAR[cuenta.servicio]) : TEXTOS.fallaSesion(error));
        return;
    }
    $('error-sesion').hidden = true;
    clearInterval(revisando);
    let veces = 0;
    revisando = setInterval(async () => {
        await cargarCuentas();
        if (++veces >= 20 || estado.cuentas[nombre]?.sesion)
            clearInterval(revisando);
    }, 15000);
}

function interruptor(id, activo) {
    $(id).setAttribute('aria-checked', String(Boolean(activo)));
}

function pintarRenovar() {
    const r = estado.renovar;
    interruptor('renovar', r.activo);
    interruptor('renovar-config', r.activo);
    $('renovar').closest('.fila').querySelector('.fila-icono').classList.toggle('activo', Boolean(r.activo));
    $('renovar-resumen').textContent = !r.activo ? TEXTOS.resumen : r.proximo ? TEXTOS.proximo(cuando(r.proximo)) : TEXTOS.sinPendientes;

    const cuentas = $('cuentas');
    cuentas.replaceChildren(...(r.disponibles || []).map(nombre => {
        const cuenta = estado.cuentas[nombre] || {servicio: nombre, iniciales: ''};
        const chip = elemento('button', 'chip', tituloCuenta(cuenta));
        chip.title = [tituloCuenta(cuenta), cuenta.nombre].filter(Boolean).join(' · ');
        chip.setAttribute('aria-pressed', String(r.cuentas?.[nombre] === true));
        chip.onclick = () => cambiarRenovar({cuentas: {...r.cuentas, [nombre]: r.cuentas?.[nombre] !== true}});
        return chip;
    }));

    const desde = Number.isInteger(r.desde) ? r.desde : 6;
    const hasta = Number.isInteger(r.hasta) ? r.hasta : 24;
    $('desde').replaceChildren(...Array.from({length: 24}, (_, h) => new Option(hora(h), h, false, h === desde)));
    $('hasta').replaceChildren(new Option(TEXTOS.todoElDia, 24, false, hasta >= 24),
        ...Array.from({length: 23 - desde}, (_, i) => new Option(hora(desde + i + 1), desde + i + 1, false, desde + i + 1 === hasta)));

    $('dias').replaceChildren(...TEXTOS.letras.map((letra, i) => {
        const chip = elemento('button', 'chip', letra);
        const elegido = (r.dias || []).includes(i);
        chip.setAttribute('aria-pressed', String(elegido));
        chip.onclick = () => cambiarRenovar({dias: elegido ? r.dias.filter(d => d !== i) : [...(r.dias || []), i].sort((a, b) => a - b)});
        return chip;
    }));

    const ventanas = (r.vista || []).map(([a, b]) => `${reloj(a)}–${reloj(b)}`);
    $('vista').hidden = ventanas.length === 0;
    $('vista').textContent = `${TEXTOS.ventanas}: ${ventanas.join(' · ')}`;
    const ultimo = (r.historial || []).at(-1);
    $('historial').hidden = !ultimo;
    if (ultimo) {
        $('historial').textContent = `${ultimo.ok ? '✓' : '✗'} ${ultimo.cuenta} · ${cuando(ultimo.ts)}`
            + (ultimo.ok && ultimo.tokens ? ` · ${ultimo.tokens} tokens` : '') + (!ultimo.ok && ultimo.error ? ` · ${ultimo.error}` : '');
    }
    ajustarAlto();
}

function pintarAvisos() {
    const avisos = estado.avisos;
    interruptor('avisos', avisos.activo);
    $('icono-avisos').classList.toggle('activo', Boolean(avisos.activo));
    $('avisos-detalle').hidden = !avisos.activo;
    $('tema').textContent = avisos.tema || '';
    const filas = avisos.qr || [], lado = filas.length + 4;
    $('ver-qr').hidden = !filas.length;
    $('qr-svg').setAttribute('viewBox', `0 0 ${lado} ${lado}`);
    $('qr-svg').innerHTML = `<rect width="${lado}" height="${lado}" fill="#fff"/><path fill="#000" d="${
        filas.flatMap((fila, y) => [...fila].map((c, x) => c === '1' ? `M${x + 2} ${y + 2}h1v1h-1z` : '')).join('')}"/>`;
    $('umbrales').replaceChildren(...[75, 80, 90, 95, 100].map(nivel => {
        const chip = elemento('button', 'chip', String(nivel));
        chip.setAttribute('aria-pressed', String((avisos.umbrales || []).includes(nivel)));
        chip.onclick = () => {
            const elegidos = avisos.umbrales || [];
            cambiarAvisos({umbrales: elegidos.includes(nivel) ? elegidos.filter(n => n !== nivel) : [...elegidos, nivel].sort((a, b) => a - b)});
        };
        return chip;
    }));
    $('eventos').replaceChildren(...EVENTOS.map(([clave, etiqueta]) => {
        const chip = elemento('button', 'chip', etiqueta);
        chip.setAttribute('aria-pressed', String(avisos.eventos?.[clave] === true));
        chip.onclick = () => cambiarAvisos({eventos: {[clave]: avisos.eventos?.[clave] !== true}});
        return chip;
    }));
    ajustarAlto();
}

const METRICAS = mac ? ['cpu', 'ram'] : ['cpu', 'ram', 'gpu'];
const metricaVisible = m => METRICAS.includes(m) && estado.prefs[m] !== false;

function pintarServiciosConfiguracion() {
    const entradas = Object.entries(estado.cuentas);
    const activas = entradas.filter(([, cuenta]) => cuenta.activa).length;
    $('servicios-config').replaceChildren(...entradas.map(([nombre, cuenta], indice) => {
        const fila = elemento('div', 'cuenta-fila');
        fila.setAttribute('role', 'listitem');
        const principal = elemento('div', 'cuenta-principal');
        const avatar = elemento('span', `cuenta-avatar${cuenta.activa ? '' : ' apagada'}`, cuenta.iniciales);
        avatar.setAttribute('aria-hidden', 'true');
        const texto = elemento('div', 'fila-texto');
        if (editandoCuenta === nombre) {
            const campo = elemento('input', 'cuenta-nombre-input');
            campo.value = cuenta.alias || '';
            campo.placeholder = cuenta.original || '';
            campo.maxLength = 24;
            campo.autocomplete = 'off';
            campo.setAttribute('aria-label', TEXTOS.cambiarNombre);
            let finalizado = false;
            const terminar = guardar => {
                if (finalizado)
                    return;
                finalizado = true;
                editandoCuenta = null;
                if (guardar)
                    editarCuenta(nombre, {alias: campo.value});
                else
                    pintarServiciosConfiguracion();
            };
            campo.onkeydown = evento => {
                if (evento.key === 'Enter') {
                    evento.preventDefault();
                    terminar(true);
                } else if (evento.key === 'Escape') {
                    evento.preventDefault();
                    evento.stopPropagation();
                    terminar(false);
                }
            };
            campo.onblur = () => terminar(true);
            texto.append(campo);
        } else {
            const nombreCuenta = elemento('strong', '', cuenta.nombre || cuenta.original || cuenta.servicio);
            nombreCuenta.title = nombreCuenta.textContent;
            texto.append(nombreCuenta);
        }
        const detalle = elemento('small', 'cuenta-detalle', [cuenta.servicio, cuenta.sesion ? cuenta.plan : TEXTOS.sinSesion].filter(Boolean).join(' · '));
        if (!cuenta.barra)
            detalle.insertAdjacentHTML('beforeend', ICONOS_CUENTA.oculto);
        texto.append(detalle);
        const boton = elemento('button', 'interruptor');
        const activa = cuenta.activa;
        boton.setAttribute('role', 'switch');
        boton.setAttribute('aria-label', nombre);
        boton.setAttribute('aria-checked', String(activa));
        boton.disabled = activa && activas === 1;
        boton.onclick = () => cambiarServicio(nombre, !activa);
        const mas = elemento('button', 'icono');
        mas.innerHTML = ICONOS_CUENTA.mas;
        mas.setAttribute('aria-label', TEXTOS.masOpciones);
        mas.setAttribute('aria-haspopup', 'menu');
        mas.setAttribute('aria-expanded', String(menuCuenta === nombre));
        mas.title = TEXTOS.masOpciones;
        mas.onclick = () => abrirMenuCuenta(nombre);
        const asa = elemento('button', 'asa');
        asa.innerHTML = ICONOS_CUENTA.asa;
        asa.setAttribute('aria-label', TEXTOS.arrastrar);
        asa.title = TEXTOS.arrastrar;
        asa.onkeydown = evento => {
            const paso = {ArrowUp: -1, ArrowDown: 1}[evento.key];
            if (!paso)
                return;
            evento.preventDefault();
            moverCuenta(nombre, indice + paso).then(() => $('servicios-config').querySelectorAll('.asa')[indice + paso]?.focus());
        };
        asa.onpointerdown = evento => arrastrarCuenta(evento, asa, nombre, indice);
        principal.append(asa, avatar, texto, boton, mas);
        fila.append(principal);

        if (menuCuenta === nombre) {
            const menu = elemento('div', 'menu-cuenta');
            menu.setAttribute('role', 'menu');
            menu.onkeydown = evento => {
                const opciones = [...menu.querySelectorAll('.menu-opcion:not(:disabled)')];
                const actual = opciones.indexOf(document.activeElement);
                if (evento.key === 'Escape') {
                    evento.stopPropagation();
                    abrirMenuCuenta(nombre);
                } else if (evento.key === 'ArrowDown' || evento.key === 'ArrowUp') {
                    evento.preventDefault();
                    opciones[(actual + (evento.key === 'ArrowDown' ? 1 : opciones.length - 1)) % opciones.length]?.focus();
                }
            };
            menu.append(
                opcionMenu('lapiz', TEXTOS.cambiarNombre, () => {
                    editandoCuenta = nombre;
                    pintarServiciosConfiguracion();
                    requestAnimationFrame(() => $('servicios-config').querySelector('.cuenta-nombre-input')?.focus());
                }),
                opcionMenu(cuenta.barra ? 'oculto' : 'ojo', cuenta.barra ? TEXTOS.ocultarBarra : TEXTOS.mostrarBarra,
                    () => editarCuenta(nombre, {barra: !cuenta.barra})),
                elemento('hr', 'menu-separador'),
            );
            if (!cuenta.sesion)
                menu.append(opcionMenu('sesion', TEXTOS.iniciarSesion, () => iniciarSesion(nombre)));
            else
                menu.append(
                    opcionMenu('terminal', TEXTOS.abrirTerminal, () => abrirTerminal(nombre), cuenta.cli),
                    cuenta.predeterminada
                        ? opcionMenu('equipo', TEXTOS.seUsaEquipo, () => {}, false)
                        : opcionMenu('equipo', TEXTOS.usarEquipo, () => usarCuenta(nombre)),
                );
            menu.append(opcionMenu('salir', TEXTOS.quitar, () => {
                confirmarCuenta = nombre;
                pintarServiciosConfiguracion();
            }));
            fila.append(menu);
        }

        if (confirmarCuenta === nombre) {
            const confirmar = elemento('div', 'cuenta-confirmar');
            const cancelar = elemento('button', 'chip', TEXTOS.cancelar);
            cancelar.onclick = () => {
                confirmarCuenta = null;
                pintarServiciosConfiguracion();
            };
            const quitar = elemento('button', 'chip eliminar-cuenta', TEXTOS.quitarBoton);
            quitar.onclick = () => eliminarCuenta(nombre);
            confirmar.append(elemento('span', '', TEXTOS.quitarPregunta), cancelar, quitar);
            fila.append(confirmar);
        }
        return fila;
    }));
    ajustarAlto();
}

function pintarPreferencias() {
    for (const boton of $('modo').children)
        boton.setAttribute('aria-pressed', String((boton.dataset.valor === 'libre') === Boolean(estado.prefs.libre)));
    for (const boton of $('panel').children)
        boton.setAttribute('aria-pressed', String((boton.dataset.valor === 'circulo') === Boolean(estado.prefs.circulo)));
    interruptor('inicio', estado.prefs.inicio);
    for (const chip of $('metricas').children)
        chip.setAttribute('aria-pressed', String(metricaVisible(chip.dataset.metrica)));
    const visibles = METRICAS.filter(metricaVisible);
    $('recursos').hidden = visibles.length === 0;
    $('recursos').style.gridTemplateColumns = `1fr ${'auto '.repeat(visibles.length)}`.trim();
    for (const celda of $('recursos').querySelectorAll('[data-metrica]'))
        celda.hidden = !metricaVisible(celda.dataset.metrica);
    ajustarAlto();
}

async function cambiarRenovar(cambios) {
    estado.renovar = {...estado.renovar, ...cambios};
    pintarRenovar();
    estado.renovar = await invoke('renovar_config', {cambios});
    pintarRenovar();
}

async function cambiarAvisos(cambios) {
    const anterior = estado.avisos;
    estado.avisos = {
        ...estado.avisos,
        ...cambios,
        ...(cambios.eventos ? {eventos: {...estado.avisos.eventos, ...cambios.eventos}} : {}),
    };
    pintarAvisos();
    try {
        estado.avisos = await invoke('avisos_config', {cambios});
    } catch (error) {
        estado.avisos = anterior;
        console.error(error);
    }
    pintarAvisos();
}

async function cambiarPreferencias(cambios) {
    estado.prefs = {...estado.prefs, ...cambios};
    pintarPreferencias();
    pintarServicios();
    estado.prefs = await invoke('guardar_preferencias', {cambios});
    pintarPreferencias();
}

const normalizarAlias = alias => [...alias.trim().split(/\s+/u).filter(Boolean).join(' ')].slice(0, 24).join('').trim();

function repintarCuentas() {
    pintarServiciosConfiguracion();
    pintarServicios();
    pintarRenovar();
}

async function editarCuenta(nombre, cambios) {
    const anterior = estado.cuentas;
    const cuenta = {...estado.cuentas[nombre]};
    if (typeof cambios.barra === 'boolean')
        cuenta.barra = cambios.barra;
    if (typeof cambios.alias === 'string') {
        cuenta.alias = normalizarAlias(cambios.alias) || null;
        cuenta.nombre = cuenta.alias || cuenta.original;
    }
    estado.cuentas = {...estado.cuentas, [nombre]: cuenta};
    repintarCuentas();
    try {
        estado.cuentas = await invoke('editar_cuentas', {cambios: {[nombre]: cambios}});
    } catch (error) {
        estado.cuentas = anterior;
        mostrarError(String(error));
    }
    repintarCuentas();
}

async function moverCuenta(nombre, destino) {
    const ids = Object.keys(estado.cuentas);
    const origen = ids.indexOf(nombre);
    if (origen < 0 || origen === destino || destino < 0 || destino >= ids.length)
        return;
    ids.splice(destino, 0, ids.splice(origen, 1)[0]);
    const anterior = estado.cuentas;
    estado.cuentas = Object.fromEntries(ids.map(id => [id, estado.cuentas[id]]));
    repintarCuentas();
    try {
        estado.cuentas = await invoke('ordenar_cuentas', {ids});
        estado.renovar = await invoke('renovar_estado');
    } catch (error) {
        estado.cuentas = anterior;
        mostrarError(String(error));
    }
    repintarCuentas();
}

async function cambiarServicio(nombre, activa) {
    const anterior = estado.cuentas;
    estado.cuentas = {...estado.cuentas, [nombre]: {...estado.cuentas[nombre], activa}};
    pintarServiciosConfiguracion();
    pintarServicios();
    try {
        estado.cuentas = await invoke('activar_cuentas', {cambios: {[nombre]: activa}});
        estado.renovar = await invoke('renovar_estado');
        pintarServiciosConfiguracion();
        pintarRenovar();
        await refrescar(true);
    } catch (error) {
        estado.cuentas = anterior;
        pintarServiciosConfiguracion();
        pintarServicios();
        console.error(error);
    }
}

async function eliminarCuenta(nombre) {
    confirmarCuenta = null;
    try {
        estado.cuentas = await invoke('eliminar_cuenta', {id: nombre});
        estado.renovar = await invoke('renovar_estado');
        pintarServiciosConfiguracion();
        pintarRenovar();
        await refrescar(true);
    } catch (error) {
        mostrarError(String(error));
    }
}

async function abrirTerminal(nombre) {
    const cuenta = estado.cuentas[nombre] || {};
    try {
        await invoke('abrir_terminal', {id: nombre});
    } catch (error) {
        mostrarError(String(error) === 'cli' ? TEXTOS.sinCli(cuenta.servicio || nombre, INSTALAR[cuenta.servicio]) : TEXTOS.fallaTerminal(error));
    }
}

async function usarCuenta(nombre) {
    try {
        estado.cuentas = await invoke('usar_cuenta', {id: nombre});
        estado.renovar = await invoke('renovar_estado');
        pintarServiciosConfiguracion();
        pintarRenovar();
        await refrescar(true);
    } catch (error) {
        mostrarError(String(error));
    }
}

async function agregarCuenta(servicio) {
    const boton = servicio === 'Claude' ? $('agregar-claude') : $('agregar-codex');
    boton.disabled = true;
    try {
        const resultado = await invoke('agregar_cuenta', {servicio});
        estado.cuentas = await invoke('cuentas');
        pintarServiciosConfiguracion();
        pintarAccesos();
        if (!resultado.ok)
            mostrarError(resultado.mensaje || TEXTOS.fallaSesion(servicio));
    } catch (error) {
        mostrarError(String(error));
    } finally {
        boton.disabled = false;
    }
}

async function muestrear() {
    const r = await invoke('recursos');
    $('cpu-sistema').textContent = carga(r.sistema?.cpu);
    $('ram-sistema').textContent = memoria(r.sistema?.usada, r.sistema?.total);
    $('gpu-sistema').textContent = carga(r.sistema?.gpu);
    $('cpu-propio').textContent = carga(r.propio?.cpu);
    $('ram-propio').textContent = bytes(r.propio?.ram);
    $('gpu-propio').textContent = carga(r.propio?.gpu);
}

const altoMaximo = () => Math.max(200, Math.min(900, screen.availHeight - 16));

let ajustePendiente = 0;
function ajustarAlto() {
    cancelAnimationFrame(ajustePendiente);
    ajustePendiente = requestAnimationFrame(() => {
        const menu = document.querySelector('.menu-cuenta');
        const alto = Math.max($('app').offsetHeight, menu ? menu.getBoundingClientRect().bottom + 16 : 0);
        invoke('ajustar_alto', {alto: Math.min(alto, altoMaximo())});
    });
}

function cambiarPestana(nombre, recordar = true) {
    if (!PESTANAS.includes(nombre))
        nombre = 'general';
    for (const boton of $('pestanas').children) {
        const activa = boton.dataset.pestana === nombre;
        boton.setAttribute('aria-selected', String(activa));
        boton.tabIndex = activa ? 0 : -1;
        $(boton.getAttribute('aria-controls')).hidden = !activa;
    }
    if (recordar)
        localStorage.setItem('luse-pestana', nombre);
    ajustarAlto();
}

let cancelarRestablecer = 0;
function confirmarRestablecer(confirmar) {
    clearTimeout(cancelarRestablecer);
    $('restablecer').classList.toggle('confirmar', confirmar);
    $('restablecer').textContent = confirmar ? TEXTOS.confirmar : TEXTOS.restablecer;
    $('restablecer-ayuda').textContent = confirmar ? TEXTOS.restablecerAviso : TEXTOS.restablecerAyuda;
    if (confirmar)
        cancelarRestablecer = setTimeout(() => confirmarRestablecer(false), 5000);
    ajustarAlto();
}

async function restablecer() {
    if (!$('restablecer').classList.contains('confirmar')) {
        confirmarRestablecer(true);
        return;
    }
    confirmarRestablecer(false);
    $('restablecer').disabled = true;
    try {
        estado.renovar = await invoke('restablecer');
        estado.prefs = await invoke('preferencias');
        estado.cuentas = await invoke('cuentas');
        estado.avisos = await invoke('avisos_estado');
        estado.closeGo = false;
        interruptor('closego', false);
        $('icono-closego').classList.remove('activo');
        pintarPreferencias();
        pintarServiciosConfiguracion();
        pintarRenovar();
        pintarAvisos();
        refrescar(true);
        muestrear();
    } finally {
        $('restablecer').disabled = false;
    }
}

function pintarInfo() {
    const info = estado.info;
    const r = estado.renovar;
    const cuentas = Object.values(estado.cuentas);
    $('info-version').textContent = info.version ? TEXTOS.version(info.version) : '';
    pintarVersionNueva();
    $('fila-closego').hidden = info.closeGo === false;
    const filas = [
        ['Close & Go', info.closeGo === false ? TEXTOS.sinTapa : '', info.closeGo === false ? TEXTOS.noDisponible : estado.closeGo ? TEXTOS.activo : TEXTOS.apagado, estado.closeGo],
        ['Fresh Start', r.activo && r.proximo ? TEXTOS.proximo(cuando(r.proximo)) : '', r.activo ? TEXTOS.activo : TEXTOS.apagado, r.activo === true],
        [TEXTOS.avisosCelular, '', estado.avisos.activo ? TEXTOS.activos : TEXTOS.apagados, estado.avisos.activo === true],
        [TEXTOS.inicioWindows, '', estado.prefs.inicio ? TEXTOS.si : TEXTOS.no, estado.prefs.inicio === true],
        [TEXTOS.comandoLuse, info.terminal ? TEXTOS.escribeLuse : TEXTOS.reinstalar, info.terminal ? TEXTOS.instalado : TEXTOS.noInstalado, info.terminal === true],
        [TEXTOS.cuentasActivas, '', TEXTOS.deTotal(cuentas.filter(c => c.activa).length, cuentas.length), false],
    ];
    $('info-funciones').replaceChildren(...filas.flatMap(([nombre, detalle, valor, activa]) => {
        const dt = elemento('dt', '', nombre);
        if (detalle)
            dt.append(elemento('small', '', detalle));
        return [dt, elemento('dd', activa ? 'activa' : '', valor)];
    }));
}

function pintarVersionNueva() {
    const nueva = estado.info.nueva;
    const boton = $('instalar-version');
    boton.hidden = !nueva;
    if (!boton.disabled)
        boton.textContent = nueva ? TEXTOS.actualizarA(nueva) : '';
    $('boton-info').classList.toggle('con-version', !!nueva);
    if (nueva && !$('boton-info').classList.contains('con-errores'))
        $('boton-info').setAttribute('aria-label', TEXTOS.informacionVersion);
}

async function instalarVersion() {
    const boton = $('instalar-version');
    boton.disabled = true;
    boton.textContent = TEXTOS.actualizando;
    try {
        await invoke('instalar_version');
    } catch {
        boton.disabled = false;
        pintarVersionNueva();
        cargarErrores();
    }
}

const fechaCorta = ts => new Date(ts * 1000).toLocaleString(navigator.language, {day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit', hour12: false});

async function cargarErrores() {
    estado.errores = await invoke('errores_lista');
    const ultimo = Math.max(0, ...estado.errores.map(e => e.ts || 0));
    if (estado.pagina === 'info')
        localStorage.setItem('luse-errores-vistos', String(ultimo));
    const nuevos = ultimo > Number(localStorage.getItem('luse-errores-vistos') || 0);
    $('boton-info').classList.toggle('con-errores', nuevos);
    $('boton-info').setAttribute('aria-label', nuevos ? TEXTOS.informacionErrores : estado.info.nueva ? TEXTOS.informacionVersion : TEXTOS.informacion);
    pintarErrores();
}

function pintarErrores() {
    const lista = [...estado.errores].reverse();
    $('registro-vacio').hidden = lista.length > 0;
    $('registro-lista').hidden = $('registro-acciones').hidden = lista.length === 0;
    $('registro-lista').replaceChildren(...lista.map(e => {
        const item = elemento('li');
        const cabecera = elemento('div', 'registro-cabecera');
        cabecera.append(elemento('strong', '', e.veces > 1 ? `${e.origen} ×${e.veces}` : e.origen), elemento('small', '', fechaCorta(e.ts)));
        item.append(cabecera, elemento('p', 'registro-mensaje', e.mensaje));
        return item;
    }));
    ajustarAlto();
}

function informeErrores() {
    const lineas = estado.errores.map(e => `${new Date(e.ts * 1000).toISOString()} [${e.origen}]${e.veces > 1 ? ` ×${e.veces}` : ''} v${e.version}: ${e.mensaje}`);
    return [`LUSE ${estado.info.version || ''}`, navigator.userAgent, '', ...lineas].join('\n');
}

function mostrarPagina(pagina) {
    estado.pagina = pagina;
    cerrarMenuCuenta();
    for (const id of ['principal', 'ajustes', 'info'])
        $(id).hidden = id !== pagina;
    const principal = pagina === 'principal';
    $('volver').hidden = principal;
    $('refrescar').hidden = !principal;
    $('engranaje').hidden = !principal;
    $('boton-info').hidden = !principal;
    $('logo-luse').hidden = !principal;
    $('titulo').textContent = {principal: TEXTOS.cabecera, ajustes: TEXTOS.configuracion, info: TEXTOS.informacion}[pagina];
    if (pagina === 'info') {
        pintarInfo();
        cargarErrores();
    }
    ajustarAlto();
}

async function refrescar(forzar) {
    $('refrescar').disabled = true;
    try {
        estado.datos = await invoke('actualizar', {forzar});
        pintarServicios();
    } finally {
        $('refrescar').disabled = false;
    }
}

async function alMostrar() {
    mostrarPagina('principal');
    estado.closeGo = await invoke('close_go_estado');
    interruptor('closego', estado.closeGo);
    $('icono-closego').classList.toggle('activo', estado.closeGo);
    estado.renovar = await invoke('renovar_estado');
    pintarRenovar();
    estado.avisos = await invoke('avisos_estado');
    pintarAvisos();
    refrescar(false);
    muestrear();
    cargarCuentas();
    cargarErrores();
}

async function iniciar() {
    if (!es) {
        document.documentElement.lang = 'en';
        for (const e of document.querySelectorAll('[data-t]'))
            e.textContent = ETIQUETAS_EN[e.dataset.t] ?? e.textContent;
    }
    if (mac) {
        TEXTOS.inicioWindows = es ? 'Abrir al iniciar sesión' : 'Open at login';
        document.querySelector('[data-t="inicioWindows"]').textContent = TEXTOS.inicioWindows;
        document.querySelector('#metricas [data-metrica="gpu"]').hidden = true;
    }
    for (const nombre of ['notaNtfy', 'notaQr'])
        document.querySelector(`[data-t="${nombre}"]`).textContent = TEXTOS[nombre];
    $('titulo').textContent = TEXTOS.cabecera;
    const fijarAltoMaximo = () => document.documentElement.style.setProperty('--alto-max', `${altoMaximo()}px`);
    fijarAltoMaximo();
    window.addEventListener('resize', fijarAltoMaximo);
    for (const panel of document.querySelectorAll('.desplazable, .panel-ajustes, #info'))
        panel.addEventListener('scroll', () => {
            if (!document.querySelector('.asa:active'))
                cerrarMenuCuenta();
        }, {passive: true});
    for (const nombre of ['Claude', 'Codex'])
        estado.logos[nombre] = await invoke('logo', {servicio: nombre});
    $('icono-closego').innerHTML = await invoke('logo', {servicio: 'closego'});
    $('icono-renovar').innerHTML = await invoke('logo', {servicio: 'freshstart'});
    const logoLuse = await invoke('logo', {servicio: 'luse'});
    $('logo-luse').src = $('logo-info').src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(logoLuse)}`;

    $('volver').onclick = () => mostrarPagina('principal');
    $('engranaje').onclick = () => mostrarPagina('ajustes');
    $('boton-info').onclick = () => mostrarPagina('info');
    $('instalar-version').onclick = instalarVersion;
    for (const boton of document.querySelectorAll('[data-enlace]'))
        boton.onclick = () => invoke('abrir', {destino: boton.dataset.enlace});
    document.addEventListener('pointerdown', e => {
        if (!e.target.closest('.menu-cuenta, [aria-haspopup="menu"]'))
            cerrarMenuCuenta();
    });
    $('refrescar').onclick = () => refrescar(true);
    $('renovar').onclick = () => cambiarRenovar({activo: estado.renovar.activo !== true});
    $('renovar-config').onclick = () => cambiarRenovar({activo: estado.renovar.activo !== true});
    $('avisos').onclick = () => cambiarAvisos({activo: estado.avisos.activo !== true});
    $('copiar-tema').onclick = async () => {
        await navigator.clipboard.writeText(estado.avisos.tema || '');
        $('copiar-tema').textContent = TEXTOS.copiado;
        setTimeout(() => $('copiar-tema').textContent = TEXTOS.copiar, 1500);
    };
    $('ver-qr').onclick = () => {
        const abrir = $('qr-tema').hidden;
        $('qr-tema').hidden = !abrir;
        $('ver-qr').setAttribute('aria-expanded', String(abrir));
        document.querySelector('[data-t="notaNtfy"]').hidden = abrir;
        ajustarAlto();
    };
    $('probar-avisos').onclick = async () => {
        $('probar-avisos').disabled = true;
        try {
            await invoke('avisos_probar');
        } finally {
            $('probar-avisos').disabled = false;
        }
    };
    $('desde').onchange = e => {
        const desde = Number(e.target.value);
        cambiarRenovar({desde, hasta: Math.max(estado.renovar.hasta ?? 24, desde + 1)});
    };
    $('hasta').onchange = e => cambiarRenovar({hasta: Number(e.target.value)});
    $('restablecer').onclick = restablecer;
    $('copiar-registro').onclick = async () => {
        await navigator.clipboard.writeText(informeErrores());
        $('copiar-registro').textContent = TEXTOS.copiado;
        setTimeout(() => $('copiar-registro').textContent = TEXTOS.copiarInforme, 1500);
    };
    $('borrar-registro').onclick = async () => {
        await invoke('borrar_errores');
        await cargarErrores();
    };
    $('agregar-claude').onclick = () => agregarCuenta('Claude');
    $('agregar-codex').onclick = () => agregarCuenta('Codex');
    $('inicio').onclick = () => cambiarPreferencias({inicio: estado.prefs.inicio !== true});
    for (const boton of $('modo').children)
        boton.onclick = () => cambiarPreferencias({libre: boton.dataset.valor === 'libre'});
    for (const boton of $('panel').children)
        boton.onclick = () => cambiarPreferencias({circulo: boton.dataset.valor === 'circulo'});
    for (const chip of $('metricas').children)
        chip.onclick = () => cambiarPreferencias({[chip.dataset.metrica]: !metricaVisible(chip.dataset.metrica)});
    for (const boton of $('pestanas').children)
        boton.onclick = () => cambiarPestana(boton.dataset.pestana);
    $('pestanas').onkeydown = e => {
        const actual = PESTANAS.indexOf(document.activeElement.dataset.pestana);
        let siguiente = actual;
        if (e.key === 'ArrowRight')
            siguiente = (actual + 1) % PESTANAS.length;
        else if (e.key === 'ArrowLeft')
            siguiente = (actual - 1 + PESTANAS.length) % PESTANAS.length;
        else if (e.key === 'Home')
            siguiente = 0;
        else if (e.key === 'End')
            siguiente = PESTANAS.length - 1;
        else
            return;
        e.preventDefault();
        cambiarPestana(PESTANAS[siguiente]);
        $(`pestana-${PESTANAS[siguiente]}`).focus();
    };
    cambiarPestana(localStorage.getItem('luse-pestana'), false);
    $('closego').onclick = async () => {
        const activar = !estado.closeGo;
        estado.closeGo = activar;
        interruptor('closego', activar);
        $('closego').disabled = true;
        try {
            estado.closeGo = await invoke('close_go', {activar});
        } catch (error) {
            estado.closeGo = !activar;
            if (error !== 'sin-tapa')
                registrarError('Close & Go', error);
        } finally {
            $('closego').disabled = false;
            interruptor('closego', estado.closeGo);
            $('icono-closego').classList.toggle('activo', estado.closeGo);
        }
    };
    document.addEventListener('keydown', e => {
        if (e.key === 'Escape')
            estado.pagina !== 'principal' ? mostrarPagina('principal') : window.__TAURI__.window.getCurrentWindow().hide();
    });

    await listen('datos', e => {
        estado.datos = e.payload;
        pintarServicios();
    });
    await listen('renovar', e => {
        estado.renovar = e.payload;
        pintarRenovar();
    });
    await listen('close_go', e => {
        estado.closeGo = e.payload;
        interruptor('closego', estado.closeGo);
        $('icono-closego').classList.toggle('activo', estado.closeGo);
    });
    await listen('mostrar', alMostrar);
    await listen('version_nueva', e => {
        estado.info = {...estado.info, nueva: e.payload};
        pintarVersionNueva();
    });

    estado.info = await invoke('info');
    pintarInfo();
    estado.prefs = await invoke('preferencias');
    pintarPreferencias();
    estado.cuentas = await invoke('cuentas');
    pintarServiciosConfiguracion();
    estado.datos = await invoke('datos');
    pintarServicios();
    estado.renovar = await invoke('renovar_estado');
    pintarRenovar();
    estado.avisos = await invoke('avisos_estado');
    pintarAvisos();
    cargarErrores();
    setInterval(() => {
        if (document.visibilityState === 'visible')
            muestrear();
    }, 2000);
    setInterval(pintarServicios, 30000);
}

iniciar();
