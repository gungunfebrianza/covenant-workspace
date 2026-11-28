import covenant_py
from covenant_py.cli import main


def test_product_name() -> None:
    assert covenant_py.PRODUCT_NAME == "Covenant"


def test_version_is_set() -> None:
    assert covenant_py.__version__


def test_cli_prints_version(capsys) -> None:
    assert main() == 0
    out = capsys.readouterr().out
    assert covenant_py.PRODUCT_NAME in out
    assert covenant_py.__version__ in out
