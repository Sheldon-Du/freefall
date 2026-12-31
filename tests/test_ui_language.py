"""Chinese UI language prompt reinforcement, HF mirror endpoint, and Windows pipe watch."""

from __future__ import annotations

import subprocess
import sys

import pytest

from freefall.audio import local_speech
from freefall.brain.prompt import system_prompt
from freefall.config import load_config


def test_ui_language_unset_keeps_default_prompt_unchanged(monkeypatch, tmp_path):
    monkeypatch.delenv("FREEFALL_UI_LANG", raising=False)
    monkeypatch.delenv("FREEFALL_UI_LANGUAGE", raising=False)
    cfg_file = tmp_path / "c.toml"
    cfg_file.write_text('provider = "fake:demo"\n', encoding="utf-8")
    cfg = load_config(cfg_file)
    assert cfg.ui_language == ""
    p = system_prompt(language=cfg.ui_language or cfg.stt_language)
    assert "Simplified Chinese" not in p
    assert "Traditional Chinese" not in p


def test_ui_language_zh_cn_and_zh_tw_reinforce_chinese_replies(monkeypatch, tmp_path):
    monkeypatch.setenv("FREEFALL_UI_LANG", "zh-CN")
    cfg_file = tmp_path / "c.toml"
    cfg_file.write_text('provider = "fake:demo"\n', encoding="utf-8")
    cfg = load_config(cfg_file)
    assert cfg.ui_language == "zh-CN"

    guide_cn = system_prompt(guide=True, platform="windows", language=cfg.ui_language, draw=False)
    assert "Simplified Chinese" in guide_cn
    assert "简体中文" in guide_cn
    assert "Command words stay in English" in guide_cn

    guide_tw = system_prompt(guide=True, platform="windows", language="zh-TW", draw=False)
    assert "Traditional Chinese" in guide_tw
    assert "繁體中文" in guide_tw

    # Non-regional ISO codes keep the original LANGUAGE_PROMPT format.
    plain_fr = system_prompt(language="fr")
    assert "the user speaks French" in plain_fr


def test_ui_language_from_toml(monkeypatch, tmp_path):
    monkeypatch.delenv("FREEFALL_UI_LANG", raising=False)
    monkeypatch.delenv("FREEFALL_UI_LANGUAGE", raising=False)
    cfg_file = tmp_path / "brain.toml"
    cfg_file.write_text('provider = "fake:demo"\nui_language = "zh-CN"\n', encoding="utf-8")
    cfg = load_config(cfg_file)
    assert cfg.ui_language == "zh-CN"


def test_hf_endpoint_allows_https_mirror_only(monkeypatch):
    monkeypatch.delenv("FREEFALL_HF_ENDPOINT", raising=False)
    assert local_speech.hf_endpoint() == "https://huggingface.co"

    monkeypatch.setenv("FREEFALL_HF_ENDPOINT", "https://hf-mirror.com/")
    assert local_speech.hf_endpoint() == "https://hf-mirror.com"

    monkeypatch.setenv("FREEFALL_HF_ENDPOINT", "http://insecure.example.com")
    assert local_speech.hf_endpoint() == "https://huggingface.co"


def test_windows_exit_watch_allows_native_imports_while_app_is_alive():
    if sys.platform != "win32":
        pytest.skip("Windows pipe and DLL loader")
    pytest.importorskip("numpy")
    code = """
import time
from freefall.cli import exit_with_app
exit_with_app()
time.sleep(0.3)
import numpy
from PIL import Image
Image.preinit()
"""
    with subprocess.Popen([sys.executable, "-c", code], stdin=subprocess.PIPE) as child:
        try:
            assert child.wait(timeout=15) == 0
        finally:
            if child.poll() is None:
                child.kill()
