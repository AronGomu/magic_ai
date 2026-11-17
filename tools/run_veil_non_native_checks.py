"""Focused tooling regressions, with an explicit read-only historical evidence root.
Historical verifier results retain their historical pending-translation scope.
"""
import argparse
from pathlib import Path
import unittest
import verify_veil_original as historical
import test_veil_original as historical_tests


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--history-root', type=Path, required=True)
    args = parser.parse_args()
    root = args.history_root.resolve(strict=True)
    historical.ROOT = root
    historical.validate_receipt.__defaults__ = (root,)
    historical_tests.ROOT = root
    suite = unittest.defaultTestLoader.discover(str(Path(__file__).parent), 'test_veil*.py')
    for module in ('test_m01_source_manifest', 'test_m02_native'):
        suite.addTests(unittest.defaultTestLoader.loadTestsFromName(module))
    return 0 if unittest.TextTestRunner(verbosity=2).run(suite).wasSuccessful() else 1


if __name__ == '__main__':
    raise SystemExit(main())
