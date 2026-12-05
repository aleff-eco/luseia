import json, os, subprocess, unittest
from datetime import datetime
from importlib.machinery import SourceFileLoader
from importlib.util import module_from_spec, spec_from_loader

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
cargador = SourceFileLoader("ai_uso", os.path.join(RAIZ, "ai-uso"))
ai = module_from_spec(spec_from_loader("ai_uso", cargador))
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
        self.sesiones, self.servicios, self.guardado = set(), {}, {}
        self.originales = ai.sesion_iniciada, ai.leer
        ai.sesion_iniciada = lambda n: n in self.sesiones
        ai.leer = lambda ruta, *_: self.servicios if ruta == ai.SERVICIOS else self.guardado

    def tearDown(self):
        ai.sesion_iniciada, ai.leer = self.originales

    def elegidas(self):
        return {n for n, v in ai.config()["cuentas"].items() if v}

    def test_por_defecto_segun_sesiones(self):
        for sesiones, esperado in (((), {"Claude"}), (("Codex",), {"Codex"}), (("Claude", "Codex"), {"Claude", "Codex"})):
            with self.subTest(sesiones):
                self.sesiones = set(sesiones)
                self.assertEqual(self.elegidas(), esperado)

    def test_servicio_desactivado(self):
        self.sesiones, self.servicios = {"Claude", "Codex"}, {"Codex": False}
        self.assertEqual(self.elegidas(), {"Claude"})
        self.assertFalse(ai.activa("Codex"))

    def test_respeta_lo_elegido(self):
        self.sesiones = {"Claude", "Codex"}
        self.guardado = ai.validar({"cuentas": {"Codex": False}}, ai.config())
        self.assertTrue(self.guardado["elegidas"])
        self.assertEqual(self.elegidas(), {"Claude"})


class Resultados(unittest.TestCase):
    def setUp(self):
        self.recibido = []
        self.original, ai.recibir = ai.recibir, lambda rl, t: self.recibido.append(rl)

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
