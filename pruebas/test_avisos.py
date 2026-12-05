import os, unittest
from importlib.machinery import SourceFileLoader
from importlib.util import module_from_spec, spec_from_loader

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
cargador = SourceFileLoader("ai_uso_avisos", os.path.join(RAIZ, "ai-uso"))
ai = module_from_spec(spec_from_loader("ai_uso_avisos", cargador))
cargador.exec_module(ai)

AHORA = 1_800_000_000
APAGADO = {**ai.BASE, "activo": False}
CFG = {**ai.AVISOS_BASE, "activo": True, "tema": "luse-prueba"}


def uso(sesion, reinicio=AHORA + 3600, **extra):
    return {"Claude": {"sesion": sesion, "reinicio": reinicio, "actualizado": AHORA, **extra}}


def claves(avisos):
    return [(c, a["title"]) for c, a in avisos]


class Umbrales(unittest.TestCase):
    def test_primer_calculo_no_avisa(self):
        estado = {}
        self.assertEqual(ai.avisos_uso(CFG, estado, {}, uso(97), APAGADO, AHORA), [])
        self.assertEqual(estado["uso"]["Claude"]["nivel"], 95)

    def test_avisa_una_vez_por_umbral_y_ventana(self):
        estado = {}
        ai.avisos_uso(CFG, estado, {}, uso(50), APAGADO, AHORA)
        self.assertEqual(len(ai.avisos_uso(CFG, estado, {}, uso(82), APAGADO, AHORA)), 1)
        self.assertEqual(ai.avisos_uso(CFG, estado, {}, uso(85), APAGADO, AHORA), [])
        avisos = ai.avisos_uso(CFG, estado, {}, uso(96, AHORA + 3650), APAGADO, AHORA)
        self.assertEqual(avisos[0][1]["priority"], 4)
        self.assertEqual(len(ai.avisos_uso(CFG, estado, {}, uso(81, AHORA + 5 * 3600), APAGADO, AHORA)), 1)

    def test_semana(self):
        estado = {}
        ai.avisos_uso(CFG, estado, {}, uso(1, semana=80, reinicio_semana=AHORA + 86400), APAGADO, AHORA)
        avisos = ai.avisos_uso(CFG, estado, {}, uso(1, semana=91, reinicio_semana=AHORA + 86400), APAGADO, AHORA)
        self.assertEqual([a["tags"] for _, a in avisos], [["calendar"]])


class Eventos(unittest.TestCase):
    def test_sesion_vencida_una_vez(self):
        estado, vencida = {}, uso(None, None, codigo=401, fallo=AHORA + 1)
        self.assertEqual([c for c, _ in ai.avisos_uso(CFG, estado, {}, vencida, APAGADO, AHORA)], ["sesion"])
        self.assertEqual(ai.avisos_uso(CFG, estado, {}, vencida, APAGADO, AHORA), [])

    def test_listo_y_fresh(self):
        prev = uso(40, AHORA - 60)
        self.assertEqual([c for c, _ in ai.avisos_uso(CFG, {}, prev, uso(0, None), APAGADO, AHORA)], ["listo"])
        fresh = {**ai.BASE, "activo": True, "cuentas": {"Claude": True}, "desde": 0, "hasta": 24, "dias": list(range(7))}
        self.assertEqual(ai.avisos_uso(CFG, {}, prev, uso(0, None), fresh, AHORA), [])

    def test_ping(self):
        estado = {}
        ok = ai.avisos_ping("Claude", {"ok": True, "reinicio": AHORA + ai.VENTANA}, 0, AHORA, ai.BASE, AHORA, estado)
        self.assertIn("\n", ok[0][1]["message"])
        otra = ai.avisos_ping("Claude", {"ok": True}, 0, AHORA, ai.BASE, AHORA + 60, estado)
        self.assertNotIn("\n", otra[0][1]["message"])
        self.assertEqual(claves(ai.avisos_ping("Codex", {"ok": False}, 0, AHORA, ai.BASE, AHORA, {}))[0][0], "fallo")
        self.assertEqual(ai.avisos_ping("Codex", {"ok": False}, 1, AHORA, ai.BASE, AHORA, {}), [])


class Config(unittest.TestCase):
    def test_validar(self):
        cfg = ai.avisos_validar({"activo": True, "servidor": "ftp://x", "tema": "mal tema", "umbrales": [80, 33],
                                 "eventos": {"listo": False, "otro": True}}, ai.AVISOS_BASE)
        self.assertEqual(cfg["servidor"], "https://ntfy.sh")
        self.assertRegex(cfg["tema"], r"^luse-[0-9a-f]{20}$")
        self.assertEqual(cfg["umbrales"], [80, 95, 100])
        self.assertFalse(cfg["eventos"]["listo"])
        self.assertNotIn("otro", cfg["eventos"])
        cfg = ai.avisos_validar({"servidor": "https://ntfy.ejemplo.com/", "umbrales": [100, 75, 75]}, cfg)
        self.assertEqual((cfg["servidor"], cfg["umbrales"]), ("https://ntfy.ejemplo.com", [75, 100]))


if __name__ == "__main__":
    unittest.main()
