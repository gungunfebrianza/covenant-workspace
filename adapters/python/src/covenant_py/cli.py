"""Entry point for the `covenant-py` console script."""

from covenant_py import PRODUCT_NAME, __version__


def main() -> int:
    print(f"{PRODUCT_NAME} Python adapter {__version__}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
