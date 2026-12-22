import json, os, shutil, subprocess, tempfile, unittest
from datetime import datetime
from importlib.machinery import SourceFileLoader
from importlib.util import module_from_spec, spec_from_loader

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
cargador = SourceFileLoader("luse", os.path.join(RAIZ, "luse"))
ai = module_from_spec(spec_from_loader("luse", cargador))
cargador.exec_module(ai)
CASOS = json.load(open(os.path.join(RAIZ, "pruebas", "casos-renovar.json")))


def f(texto):
    return datetime.fromisoformat(texto) if texto else None


class Siguiente(unittest.TestCase):
    def test_casos(self):
        for c in CASOS["siguiente"]:
            with self.subTest(c["nombre"]):
                t = ai.siguiente(f(c["ahora"]), CASOS["configs"][c["config"]], f(c.get("reinicio")),
                                 f(c.get("semana_hasta")), f(c.get("reintentar")))
                self.assertEqual(t, f(c["espera"]))

    def test_vista(self):
        for c in CASOS["vista"]:
            with self.subTest(c["config"]):
                v = ai.vista(CASOS["configs"][c["config"]], f(c["dia"]))
                self.assertEqual([[a.strftime("%H:%M"), b.strftime("%H:%M")] for a, b in v], c["ventanas"])


class Validar(unittest.TestCase):
    def setUp(self):
        self.lista = ai.lista_cuentas
        ai.lista_cuentas = lambda: [{"id": "Claude"}, {"id": "Codex"}]

    def tearDown(self):
        ai.lista_cuentas = self.lista

    def test_rechaza_valores_invalidos(self):
        cfg = ai.validar({"desde": 20, "hasta": 8, "dias": [9], "activo": "si", "cuentas": {"Otro": True}}, ai.BASE)
        self.assertEqual({k: cfg[k] for k in ("desde", "hasta", "dias", "activo")},
                         {k: ai.BASE[k] for k in ("desde", "hasta", "dias", "activo")})
        self.assertNotIn("Otro", cfg["cuentas"])

    def test_acepta_cambios(self):
        cfg = ai.validar({"desde": 7, "hasta": 18, "dias": [4, 0, 0], "activo": True, "cuentas": {"Codex": True}}, ai.BASE)
        self.assertEqual((cfg["desde"], cfg["hasta"], cfg["dias"], cfg["activo"], cfg["cuentas"]["Codex"]),
                         (7, 18, [0, 4], True, True))


class Cuentas(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.originales = {k: getattr(ai, k) for k in ("HOME", "CARPETA", "CUENTAS", "SERVICIOS", "RENOVAR", "CACHE",
                                                       "ESTADO", "LOCAL", "SIN_CLI", "binario", "en_uso")}
        ai.HOME = self.tmp
        ai.CARPETA = {"Claude": os.path.join(self.tmp, ".claude"), "Codex": os.path.join(self.tmp, ".codex")}
        for clave, nombre in (("CUENTAS", "cuentas.json"), ("SERVICIOS", "servicios.json"), ("RENOVAR", "renovar.json"),
                              ("CACHE", "cache.json"), ("ESTADO", "estado.json"), ("LOCAL", "local.json"),
                              ("SIN_CLI", "sin-cli.json")):
            setattr(ai, clave, os.path.join(self.tmp, "cfg", nombre))
        ai.binario = lambda *_: None
        ai.en_uso = lambda _: False

    def tearDown(self):
        for k, v in self.originales.items():
            setattr(ai, k, v)
        shutil.rmtree(self.tmp)

    def claude(self, carpeta, correo, global_=False, uuid=None):
        os.makedirs(os.path.join(self.tmp, carpeta), exist_ok=True)
        sesion = {"accessToken": carpeta, **({"accountUuid": uuid} if uuid else {})}
        ai.guardar(os.path.join(self.tmp, carpeta, ".credentials.json"), {"claudeAiOauth": sesion})
        identidad = os.path.join(self.tmp, ".claude.json") if global_ else os.path.join(self.tmp, carpeta, ".claude.json")
        ai.guardar(identidad, {"oauthAccount": {"displayName": "Nombre", "emailAddress": correo, "accountUuid": uuid}})

    def test_tres_cuentas_de_claude(self):
        self.claude(".claude", "ae@ejemplo.com", global_=True)
        self.claude(".claude-2", "ae@otro.com")
        self.claude(".claude-trabajo", "mr@ejemplo.com")
        info = ai.cuentas_info()
        self.assertEqual(list(info), ["Claude", "Claude-2", "Claude-trabajo"])
        self.assertEqual([c["iniciales"] for c in info.values()], ["AE", "AE2", "MR"])
        self.assertTrue(all(c["multiple"] for c in info.values()))
        self.assertEqual(info["Claude-2"]["etiqueta"], "Claude · AE2")
        self.assertEqual(set(ai.config()["cuentas"]), set(info))

    def test_identidad_de_la_sesion_guardada(self):
        self.claude(".claude", "otra@ejemplo.com", global_=True, uuid="vieja")
        ai.guardar(os.path.join(self.tmp, ".claude", ".credentials.json"),
                   {"claudeAiOauth": {"accessToken": "t", "accountUuid": "nueva", "subscriptionType": "team"}})
        info = ai.cuentas_info()["Claude"]
        self.assertEqual((info["nombre"], info["iniciales"], info["plan"]), ("Claude", "1", "Team"))
        ai.guardar(os.path.join(self.tmp, ".claude", ".claude.json"),
                   {"oauthAccount": {"emailAddress": "real@ejemplo.com", "accountUuid": "nueva"}})
        self.assertEqual(ai.cuentas_info()["Claude"]["nombre"], "real@ejemplo.com")

    def test_variable_de_la_cuenta(self):
        predeterminada = {"id": "Claude", "servicio": "Claude", "dir": os.path.join(self.tmp, ".claude")}
        otra = {"id": "Claude", "servicio": "Claude", "dir": os.path.join(self.tmp, "datos", "claude")}
        self.assertTrue(ai.entorno_shell(predeterminada, "/opt/bin/claude").startswith("unset CLAUDE_CONFIG_DIR;"))
        self.assertNotIn("CLAUDE_CONFIG_DIR", ai.entorno_cuenta(predeterminada))
        self.assertTrue(ai.entorno_shell(otra, "/opt/bin/claude").startswith(f"export CLAUDE_CONFIG_DIR={otra['dir']};"))
        self.assertEqual(ai.entorno_cuenta(otra)["CLAUDE_CONFIG_DIR"], otra["dir"])

    def test_cli_desde_la_terminal(self):
        cli = os.path.join(self.tmp, "codex")
        shell = os.path.join(self.tmp, "shell")
        for ruta, texto in ((cli, "#!/bin/sh\n"), (shell, f"#!/bin/sh\necho aviso\necho {cli}\n")):
            with open(ruta, "w") as f:
                f.write(texto)
            os.chmod(ruta, 0o755)
        anterior = os.environ.get("SHELL")
        os.environ["SHELL"] = shell
        try:
            ai.ruta_de_la_terminal.cache_clear()
            self.assertEqual(ai.ruta_de_la_terminal("Codex"), cli)
        finally:
            os.environ["SHELL"] = anterior or ""
            ai.ruta_de_la_terminal.cache_clear()
        self.assertEqual(ai.leer(ai.RENOVAR, "rutas", "Codex"), cli)

    def test_cli_ausente_se_recuerda(self):
        shell = os.path.join(self.tmp, "shell")
        marca = os.path.join(self.tmp, "llamadas")
        with open(shell, "w") as f:
            f.write(f"#!/bin/sh\necho x >> {marca}\n")
        os.chmod(shell, 0o755)
        anterior = os.environ.get("SHELL")
        os.environ["SHELL"] = shell
        try:
            for _ in range(2):
                ai.ruta_de_la_terminal.cache_clear()
                self.assertIsNone(ai.ruta_de_la_terminal("Codex"))
        finally:
            os.environ["SHELL"] = anterior or ""
            ai.ruta_de_la_terminal.cache_clear()
        self.assertEqual(open(marca).read(), "x\n")

    def test_migra_servicios(self):
        self.claude(".claude", "Aleff", global_=True)
        ai.guardar(ai.SERVICIOS, {"Claude": False})
        self.assertFalse(ai.cuentas_info()["Claude"]["activa"])
        self.assertFalse(os.path.exists(ai.SERVICIOS))

    def test_agregar_y_eliminar(self):
        self.claude(".claude", "Aleff", global_=True)
        nueva = ai.agregar_cuenta("Claude", abrir=False)["id"]
        self.assertEqual(nueva, "Claude-2")
        carpeta = ai.cuenta(nueva)["dir"]
        self.assertTrue(os.path.isdir(carpeta))
        ai.eliminar_cuenta(nueva)
        self.assertFalse(os.path.exists(carpeta))
        self.assertIsNone(ai.cuenta(nueva))
        ai.eliminar_cuenta("Claude")
        self.assertEqual(ai.lista_cuentas(), [])

    def test_usar_intercambia(self):
        self.claude(".claude", "ae@ejemplo.com", global_=True)
        self.claude(".claude-2", "mr@ejemplo.com")
        self.assertTrue(ai.usar_cuenta("Claude-2")["ok"])
        info = ai.cuentas_info()
        self.assertEqual((info["Claude"]["iniciales"], info["Claude-2"]["iniciales"]), ("MR", "AE"))
        self.assertEqual(ai.leer(os.path.join(self.tmp, ".claude", ".credentials.json"), "claudeAiOauth", "accessToken"),
                         ".claude-2")

    def test_alias_orden_y_barra(self):
        self.claude(".claude", "aleff@ejemplo.com", global_=True)
        self.claude(".claude-2", "aleff@ejemplo.com")
        info = ai.editar_cuentas({"Claude-2": {"alias": "  Aleff   trabajo ", "barra": False}, "Otro": {"alias": "x"}})
        self.assertEqual((info["Claude-2"]["nombre"], info["Claude-2"]["iniciales"], info["Claude-2"]["original"]),
                         ("Aleff trabajo", "AT", "aleff@ejemplo.com"))
        self.assertFalse(info["Claude-2"]["barra"])
        self.assertEqual(list(ai.ordenar_cuentas(["Claude-2", "x"])), ["Claude-2", "Claude"])
        self.assertTrue(ai.usar_cuenta("Claude-2")["ok"])
        info = ai.cuentas_info()
        self.assertEqual((info["Claude"]["alias"], info["Claude"]["barra"], info["Claude-2"]["alias"]),
                         ("Aleff trabajo", False, None))
        self.assertEqual(ai.editar_cuentas({"Claude": {"alias": " "}})["Claude"]["nombre"], "aleff@ejemplo.com")

    def test_qr(self):
        m = ai.qr("https://ejemplo.com/" + "x" * 300)
        self.assertEqual(len(m), 17 + 4 * 11)
        self.assertTrue(all(m[0][:7]) and all(m[6][:7]) and not any(m[1][1:6]))


class Resultados(unittest.TestCase):
    def setUp(self):
        self.recibido = []
        self.original, ai.recibir = ai.recibir, lambda rl, *_: self.recibido.append(rl)

    def tearDown(self):
        ai.recibir = self.original

    def test_claude(self):
        lineas = [
            {"type": "rate_limit_event", "rate_limit_info": {"unifiedWindows": {
                "five_hour": {"utilization": 0, "resetsAt": 1796432400},
                "seven_day": {"utilization": 0.07, "resetsAt": 1797008400}}}},
            {"type": "result", "is_error": False, "result": "ok",
             "usage": {"input_tokens": 2, "cache_read_input_tokens": 707, "output_tokens": 4}},
        ]
        r = subprocess.CompletedProcess([], 0, "\n".join(map(json.dumps, lineas)), "")
        self.assertEqual(ai.resultado_claude(r), {"ok": True, "reinicio": 1796432400, "tokens": 713})
        self.assertEqual(self.recibido[0]["seven_day"], {"used_percentage": 7.0, "resets_at": 1797008400})

    def test_claude_error(self):
        r = subprocess.CompletedProcess([], 1, json.dumps({"type": "result", "is_error": True, "result": "limite"}), "")
        self.assertEqual(ai.resultado_claude(r), {"ok": False, "tokens": 0, "error": "limite"})

    def test_codex(self):
        lineas = [{"type": "turn.completed", "usage": {"input_tokens": 900, "cached_input_tokens": 800, "output_tokens": 5}}]
        r = subprocess.CompletedProcess([], 0, "\n".join(map(json.dumps, lineas)), "")
        self.assertEqual(ai.resultado_codex(r), {"ok": True, "tokens": 905})


class Anotar(unittest.TestCase):
    def test_exito_y_fallos(self):
        estado = {}
        ai.anotar(estado, "Claude", {"ok": False, "error": "x"}, 1000)
        ai.anotar(estado, "Claude", {"ok": False, "error": "x"}, 1100)
        self.assertEqual(estado["Claude"]["reintentar"], 1100 + 120)
        ai.anotar(estado, "Claude", {"ok": True, "reinicio": 5000}, 1200)
        self.assertEqual((estado["Claude"]["ventana_hasta"], estado["Claude"]["fallos"]), (5000, 0))
        ai.anotar(estado, "Codex", {"ok": True}, 1300)
        self.assertEqual(estado["Codex"]["ventana_hasta"], 1300 + ai.VENTANA)
        self.assertEqual(len(estado["historial"]), 4)


if __name__ == "__main__":
    unittest.main()
