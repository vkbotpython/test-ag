#!/usr/bin/env python3
"""Совместимость патча extension.js с последним расширением google.google-antigravity.

Скачивает VSIX из Marketplace (или берёт из кэша), распаковывает extension.js
и проверяет:
  1. паттерны PART 1 / PART 2 находятся в свежей версии;
  2. после применения патча is_already_patched() == True;
  3. повторное применение ничего не меняет (идемпотентность);
  4. если доступен node — пропатченный JS синтаксически корректен.

Только стандартная библиотека Python.

Запуск из корня репозитория:
    python test-vscode/test_extension_release.py
    python -m unittest discover -s test-vscode -v

Переменные окружения:
    AG_VSCODE_VERSION - тег версии вместо latest (например 1.13.0)
    AG_VSCODE_CACHE   - каталог кэша VSIX между запусками
"""
import gzip
import io
import json
import os
import shutil
import sys
import tempfile
import unittest
import urllib.request
import zipfile

PUBLISHER = "google"
EXTENSION = "google-antigravity"
VSIX_URL = (
    "https://marketplace.visualstudio.com/_apis/public/gallery/publishers/"
    "%s/vsextensions/%s/%s/vspackage" % (PUBLISHER, EXTENSION, "%s")
)
USER_AGENT = "open-antigravity-patcher-compat-test"

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "source"))

from patcher.vscode import patcher as vp  # noqa: E402


class VscodeExtensionCompatibilityTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        version = os.environ.get("AG_VSCODE_VERSION") or "latest"
        cache_dir = os.environ.get("AG_VSCODE_CACHE")
        if cache_dir:
            os.makedirs(cache_dir, exist_ok=True)
            cls.workdir = cache_dir
            cls._cleanup = False
        else:
            cls.workdir = tempfile.mkdtemp(prefix="vscode-ext-test-")
            cls._cleanup = True

        vsix = os.path.join(cls.workdir, "%s-%s.vsix" % (EXTENSION, version))
        # latest меняется на сервере: такой кэш нельзя считать актуальным.
        if version == "latest" or not os.path.isfile(vsix) or os.path.getsize(vsix) < 1000:
            req = urllib.request.Request(VSIX_URL % version,
                                         headers={"User-Agent": USER_AGENT})
            try:
                with urllib.request.urlopen(req, timeout=120) as resp, open(vsix + ".part", "wb") as f:
                    shutil.copyfileobj(resp, f, length=1024 * 1024)
            except Exception as e:
                raise unittest.SkipTest("no network access to VS Code Marketplace: %s" % e)
            os.replace(vsix + ".part", vsix)
        try:
            with open(vsix, "rb") as f:
                raw = f.read()
            if raw[:2] == b"\x1f\x8b":  # Marketplace отдаёт gzip-обёртку вокруг zip
                raw = gzip.decompress(raw)
            with zipfile.ZipFile(io.BytesIO(raw)) as z:
                cls.version = json.loads(z.read("extension/package.json"))["version"]
                entries = [n for n in z.namelist() if n.endswith("/extension.js")]
                if not entries:
                    raise ValueError("VSIX has no extension.js")
                cls.original = z.read(entries[0]).decode("utf-8")
        except Exception as e:
            raise unittest.SkipTest("could not read extension.js from VSIX: %s" % e)
        print("\nVS Code extension version: %s (%d bytes)"
              % (cls.version, os.path.getsize(vsix)))

    @classmethod
    def tearDownClass(cls):
        if getattr(cls, "_cleanup", False):
            shutil.rmtree(cls.workdir, ignore_errors=True)
        super().tearDownClass()

    def _patched(self):
        content, s1 = vp._apply_part1(self.original)
        content, s2 = vp._apply_part2(content)
        return content, s1, s2

    def test_patterns_found(self):
        """Обе части патча должны находить свои точки вставки в свежей версии."""
        _content, s1, s2 = self._patched()
        self.assertNotEqual(s1, "not-found", "PART 1 pattern not found (unsupported extension version?)")
        self.assertNotEqual(s2, "not-found", "PART 2 pattern not found (unsupported extension version?)")

    def test_patch_detected_and_idempotent(self):
        """После патча расширение распознаётся как пропатченное; повтор не меняет файл."""
        patched, s1, s2 = self._patched()
        self.assertTrue(vp.is_already_patched(patched),
                        "patched extension.js not detected (s1=%s, s2=%s)" % (s1, s2))
        again, _s1 = vp._apply_part1(patched)
        again, _s2 = vp._apply_part2(again)
        self.assertEqual(again, patched, "patch is not idempotent")
        self.assertNotEqual(self.original, patched, "patch produced no changes")

    @unittest.skipUnless(shutil.which("node"), "node is not installed")
    def test_patched_js_syntax(self):
        """node --check подтверждает, что инъекция не ломает синтаксис JS."""
        import subprocess

        patched, _s1, _s2 = self._patched()
        fd, path = tempfile.mkstemp(prefix="extension-patched-", suffix=".js")
        try:
            with os.fdopen(fd, "w", encoding="utf-8", newline="") as f:
                f.write(patched)
            result = subprocess.run(["node", "--check", path], capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, "node --check failed: %s" % result.stderr[:1000])
        finally:
            if os.path.exists(path):
                os.unlink(path)


if __name__ == "__main__":
    unittest.main(verbosity=2)
