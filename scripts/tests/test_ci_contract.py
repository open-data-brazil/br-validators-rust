"""Cobre o contrato de CI e os documentos compartilhados do repositório."""

import hashlib
import os
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[2]


class CiContractTest(unittest.TestCase):
    def test_documento_cobre_jobs_e_gate_local(self):
        contract = (ROOT / "docs/CI-CONTRACT.md").read_text(encoding="utf-8")
        for token in ["lint", "test", "coverage", "bench", "msrv", "deny", "semver", ".githooks/pre-push"]:
            self.assertIn(token, contract)
        hook = ROOT / ".githooks/pre-push"
        self.assertTrue(hook.is_file())
        self.assertTrue(os.access(hook, os.X_OK), "hook precisa ser executável")
        content = hook.read_text(encoding="utf-8")
        self.assertIn("SKIP_CI_CONTRACT", content)
        for command in [
            "cargo fmt --all --check",
            "cargo clippy --workspace --all-targets --all-features -- -D warnings",
            "cargo test --workspace --all-features",
            "cargo test -p br-validators --no-default-features",
        ]:
            self.assertIn(command, content)

    def test_workflow_tem_jobs_e_feature_cep_online(self):
        ci = (ROOT / ".github/workflows/ci.yml").read_text(encoding="utf-8")
        for job in ["  lint:", "  test:", "  coverage:", "  bench:", "  msrv:", "  deny:", "  semver:"]:
            self.assertIn(job, ci)
        self.assertIn("--no-default-features --features cep-online", ci)

    def test_documentos_e_contratos_compartilhados_existem(self):
        required = [
            "docs/CI-CONTRACT.md",
            "docs/JSON-CONTRACT.md",
            "docs/ONLINE-LOOKUP-CONTRACT.md",
            "docs/ERROR-CODES.md",
            "docs/COVERAGE-GAPS.md",
            "docs/ISS-MUNICIPAL-DECISIONS.md",
            "docs/schema/validation-result.schema.json",
            "docs/schema/lookup-result.schema.json",
            "docs/schema/cep-online-record.schema.json",
            "tools/battery/cases.json",
            "README.md",
        ]
        for doc in required:
            self.assertTrue((ROOT / doc).is_file(), f"documento ausente: {doc}")
        json_contract = (ROOT / "docs/JSON-CONTRACT.md").read_text(encoding="utf-8")
        for schema in [
            "docs/schema/validation-result.schema.json",
            "docs/schema/lookup-result.schema.json",
            "docs/schema/cep-online-record.schema.json",
            "038f3e8f91a0474ff144cc399c0389dbb72084cbd16acd6775ca9ad8054bfbf6",
        ]:
            self.assertIn(schema, json_contract)
        errors = (ROOT / "docs/ERROR-CODES.md").read_text(encoding="utf-8")
        for field in ["uf", "issuer", "tipo", "keyType", "inputKind", "brand"]:
            self.assertIn(f"`{field}`", errors)
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        for link in [
            "docs/CI-CONTRACT.md",
            "docs/JSON-CONTRACT.md",
            "docs/ONLINE-LOOKUP-CONTRACT.md",
            "docs/ERROR-CODES.md",
            "docs/COVERAGE-GAPS.md",
            "docs/ISS-MUNICIPAL-DECISIONS.md",
        ]:
            self.assertIn(link, readme)
        online = (ROOT / "docs/ONLINE-LOOKUP-CONTRACT.md").read_text(encoding="utf-8")
        self.assertIn("br-validators cep online", online)
        self.assertIn("playground", online.lower())

    def test_hash_dos_schemas_json(self):
        files = [
            "docs/schema/validation-result.schema.json",
            "docs/schema/lookup-result.schema.json",
            "docs/schema/cep-online-record.schema.json",
        ]
        payload = b"".join((ROOT / file).read_bytes().replace(b"\r\n", b"\n") for file in files)
        self.assertEqual(
            hashlib.sha256(payload).hexdigest(),
            "cd632ff2a09c0e74e0a767718c270235ca44c72cf1c96f3f89180169178fd75c",
        )
        self.assertTrue((ROOT / "docs/schema/README.md").is_file())

    def test_hook_pre_push_tem_sintaxe_valida(self):
        import shutil
        import subprocess
        if shutil.which("bash") is None:
            self.skipTest("bash ausente")
        result = subprocess.run(
            ["bash", "-n", str(ROOT / ".githooks/pre-push")],
            capture_output=True,
            text=True,
        )
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_hash_do_catalogo_da_bateria(self):
        raw = (ROOT / "tools/battery/cases.json").read_bytes().replace(b"\r\n", b"\n")
        self.assertEqual(
            hashlib.sha256(raw).hexdigest(),
            "038f3e8f91a0474ff144cc399c0389dbb72084cbd16acd6775ca9ad8054bfbf6",
        )


if __name__ == "__main__":
    unittest.main()
