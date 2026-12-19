import hashlib, os, signal, stat, tempfile, threading, time, unittest
from importlib.machinery import SourceFileLoader
from importlib.util import module_from_spec, spec_from_loader
from unittest import mock

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
cargador = SourceFileLoader("luse_archivos", os.path.join(RAIZ, "luse"))
la = module_from_spec(spec_from_loader("luse_archivos", cargador))
cargador.exec_module(la)

# Vectores del crate qrcode
QR_NTFY = """1111111001001001001111111 1000001000111111001000001 1011101011101000001011101 1011101001110010001011101
1011101000100001001011101 1000001001000001101000001 1111111010101010101111111 0000000011101110100000000
1110111110111101111000100 0000110000110100001000001 1111111011000000111000111 1010100000010111010010010
1010111100001111111001011 0001110111001000111001001 1001101101101000011100111 0111010000100110011010010
1011111111001100111111000 0000000010101110100011011 1111111011100011101011011 1000001011111100100011001
1011101010101100111111000 1011101001101111100111100 1011101010100111010010001 1000001011111101111011010
1111111011000100111100011""".split()
QR_V10 = "162b64c03294844daf40a863b33a9e60a2857a2ed9f0c8fe2b99d919e6073111"


def modo(ruta):
    return stat.S_IMODE(os.stat(ruta).st_mode)


def escribir(ruta, texto, permisos=0o644):
    with open(ruta, "w") as f:
        f.write(texto)
    os.chmod(ruta, permisos)


def leer(ruta):
    with open(ruta) as f:
        return f.read()


class Guardar(unittest.TestCase):
    def test_crea_con_0600_y_conserva_el_modo(self):
        viejo = os.umask(0o022)
        try:
            with tempfile.TemporaryDirectory() as dir:
                ruta = os.path.join(dir, "sub", "datos.json")
                la.guardar(ruta, {"token": "x"})
                self.assertEqual(modo(ruta), 0o600)
                os.chmod(ruta, 0o640)
                la.guardar(ruta, {"token": "y"})
                self.assertEqual(modo(ruta), 0o640)
                self.assertEqual(la.leer(ruta, "token"), "y")
                self.assertEqual(os.listdir(os.path.dirname(ruta)), ["datos.json"])
        finally:
            os.umask(viejo)

    def test_fallo_no_deja_temporales(self):
        with tempfile.TemporaryDirectory() as dir:
            ruta = os.path.join(dir, "datos.json")
            with self.assertRaises(TypeError):
                la.guardar(ruta, {"x": object()})
            self.assertEqual(os.listdir(dir), [])


class Intercambiar(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.a = os.path.join(self.dir.name, "uno", "auth.json")
        self.b = os.path.join(self.dir.name, "dos", "auth.json")
        os.makedirs(os.path.dirname(self.a))
        os.makedirs(os.path.dirname(self.b))

    def tearDown(self):
        self.dir.cleanup()

    def restos(self):
        return sorted(n for d in (os.path.dirname(self.a), os.path.dirname(self.b)) for n in os.listdir(d))

    def test_intercambia_con_0600(self):
        escribir(self.a, "A")
        escribir(self.b, "B")
        la.intercambiar(self.a, self.b)
        self.assertEqual((leer(self.a), leer(self.b)), ("B", "A"))
        self.assertEqual((modo(self.a), modo(self.b)), (0o600, 0o600))
        self.assertEqual(self.restos(), ["auth.json", "auth.json"])

    def test_solo_uno_existe(self):
        escribir(self.a, "A")
        la.intercambiar(self.a, self.b)
        self.assertFalse(os.path.exists(self.a))
        self.assertEqual(leer(self.b), "A")
        la.intercambiar(self.a, self.b)
        self.assertEqual(leer(self.a), "A")
        self.assertFalse(os.path.exists(self.b))

    def test_reemplazos_no_cruzan_carpetas(self):
        escribir(self.a, "A")
        escribir(self.b, "B")
        real = os.replace

        def mismo_dir(origen, destino):
            self.assertEqual(os.path.dirname(origen), os.path.dirname(destino))
            return real(origen, destino)
        with mock.patch.object(la.os, "replace", side_effect=mismo_dir):
            la.intercambiar(self.a, self.b)
        self.assertEqual((leer(self.a), leer(self.b)), ("B", "A"))

    def test_fallo_del_segundo_reemplazo_restaura(self):
        escribir(self.a, "A", 0o600)
        escribir(self.b, "B", 0o600)
        real = os.replace

        def falla_en_b(origen, destino):
            if destino == self.b:
                raise OSError(18, "Invalid cross-device link")
            return real(origen, destino)
        with mock.patch.object(la.os, "replace", side_effect=falla_en_b):
            with self.assertRaises(OSError):
                la.intercambiar(self.a, self.b)
        self.assertEqual((leer(self.a), leer(self.b)), ("A", "B"))
        self.assertEqual(self.restos(), ["auth.json", "auth.json"])

    def test_fallo_sin_a_previo_lo_quita(self):
        escribir(self.b, "B")

        def falla_en_b(ruta):
            if ruta == self.b:
                raise OSError(13, "Permission denied")
            os.unlink(ruta)
        with mock.patch.object(la.os, "remove", side_effect=falla_en_b):
            with self.assertRaises(OSError):
                la.intercambiar(self.a, self.b)
        self.assertFalse(os.path.exists(self.a))
        self.assertEqual(leer(self.b), "B")


class Bloqueo(unittest.TestCase):
    def test_reentrante_y_excluye_otros_hilos(self):
        with tempfile.TemporaryDirectory() as dir:
            ruta = os.path.join(dir, "cuentas.json")
            orden = []

            def otro():
                with la.bloqueo(ruta):
                    orden.append("otro")
            with la.bloqueo(ruta):
                with la.bloqueo(ruta):
                    hilo = threading.Thread(target=otro)
                    hilo.start()
                    time.sleep(0.2)
                    orden.append("primero")
            hilo.join(5)
            self.assertFalse(hilo.is_alive())
            self.assertEqual(orden, ["primero", "otro"])


class Banderas(unittest.TestCase):
    def test_solo_antes_del_primer_posicional(self):
        self.assertEqual(la.banderas(["cuentas", "nombre", "Claude", "--statusline"]), [])
        self.assertEqual(la.banderas(["--statusline", "--", "otro", "--json"]), ["--statusline"])
        self.assertEqual(la.banderas(["--editar-cuentas", '{"Claude": {}}', "--t1"]), ["--editar-cuentas"])
        self.assertEqual(la.banderas(["--json", "--forzar", "--t1"]), ["--json", "--forzar", "--t1"])
        self.assertEqual(la.banderas(["--iniciar-sesion", "", "--cuentas"]), ["--iniciar-sesion"])
        self.assertEqual(la.banderas([]), [])


class EnUso(unittest.TestCase):
    def test_sin_pgrep_ni_proc_asume_en_uso(self):
        with mock.patch.object(la.shutil, "which", return_value=None), \
                mock.patch.object(la, "procesos", return_value=None):
            self.assertTrue(la.en_uso("Claude"))

    def test_sin_pgrep_lee_proc(self):
        with mock.patch.object(la.shutil, "which", return_value=None), \
                mock.patch.object(la, "procesos", return_value=[]):
            self.assertFalse(la.en_uso("Claude"))


class Terminar(unittest.TestCase):
    def hijo(self, fn):
        pid = os.fork()
        if pid == 0:
            os.setsid()
            try:
                fn()
            finally:
                os._exit(0)
        return pid

    def test_codigo_de_salida(self):
        pid = self.hijo(lambda: os._exit(3))
        estado = la.terminar(pid, [None])
        self.assertTrue(os.WIFEXITED(estado))
        self.assertEqual(os.WEXITSTATUS(estado), 3)

    def test_corta_el_grupo(self):
        pid = self.hijo(lambda: time.sleep(30))
        estado = la.terminar(pid, [signal.SIGTERM])
        self.assertTrue(os.WIFSIGNALED(estado))


class Qr(unittest.TestCase):
    def test_vectores(self):
        self.assertEqual(la.qr_filas("https://ntfy.sh/luse-prueba"), QR_NTFY)
        filas = la.qr_filas("x" * 250)
        self.assertEqual(len(filas), 57)
        self.assertEqual(hashlib.sha256("\n".join(filas).encode()).hexdigest(), QR_V10)


if __name__ == "__main__":
    unittest.main()
