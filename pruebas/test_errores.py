import os, tempfile, unittest
from importlib.machinery import SourceFileLoader
from importlib.util import module_from_spec, spec_from_loader

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
cargador = SourceFileLoader("luse_errores", os.path.join(RAIZ, "luse"))
le = module_from_spec(spec_from_loader("luse_errores", cargador))
cargador.exec_module(le)


class Registro(unittest.TestCase):
    def test_agrupa_repetidos_y_limita(self):
        lista = le.agregar_error([], "app", "fallo", 1)
        lista = le.agregar_error(lista, "app", " fallo ", 2)
        self.assertEqual(lista, [{"ts": 2, "origen": "app", "mensaje": "fallo", "veces": 2}])
        for i in range(105):
            lista = le.agregar_error(lista, "app", f"otro {i}", 3)
        self.assertEqual(len(lista), 100)
        self.assertEqual(lista[-1]["mensaje"], "otro 104")

    def test_registra_y_borra_en_disco(self):
        with tempfile.TemporaryDirectory() as dir:
            ruta = os.path.join(dir, "errores.json")
            le.registrar_error("Fresh Start", "claude: 529", ruta)
            le.registrar_error("luse", "   ", ruta)
            self.assertEqual([e["origen"] for e in le.leer(ruta)], ["Fresh Start"])
            le.borrar_errores(ruta)
            self.assertIsNone(le.leer(ruta))


if __name__ == "__main__":
    unittest.main()
