#!/usr/bin/env python3
"""Local CLI, offline Chromium, pack/backup, and stdio MCP contract tests."""
import base64
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
BIN = Path(os.environ.get("OYD_BIN_DIR", ROOT / "target/debug")).resolve()
NODE = shutil.which("node")
assert NODE, "Node is required for the offline capture tests"


def run(library, *args, expected=0):
    result = subprocess.run(
        [str(BIN / "oyd"), "--library", str(library), *map(str, args)],
        text=True, capture_output=True, timeout=30,
    )
    if expected:
        assert result.returncode != 0, result.stdout
        return result.stderr
    if result.returncode:
        raise AssertionError(result.stderr)
    return json.loads(result.stdout) if result.stdout else None


def mcp(library, collection, approved, hidden, expect=None):
    with subprocess.Popen(
        [str(BIN / "oyd-mcp"), "--library", str(library), "--collection", collection],
        text=True, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
    ) as process:
        counter = 0

        def request(method, params=None, notification=False):
            nonlocal counter
            counter += 1
            payload = {"jsonrpc":"2.0", "method":method}
            if params is not None:
                payload["params"] = params
            if not notification:
                payload["id"] = counter
            process.stdin.write(json.dumps(payload) + "\n")
            process.stdin.flush()
            if notification:
                return None
            reply = json.loads(process.stdout.readline())
            assert reply["id"] == counter
            return reply

        def tool(name, arguments):
            return request("tools/call", {"name":name,"arguments":arguments})

        init = request("initialize", {"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"oyd-verification","version":"1"}})
        assert "tools" in init["result"]["capabilities"]
        request("notifications/initialized", notification=True)
        listing = request("tools/list")["result"]["tools"]
        names = {item["name"] for item in listing}
        assert names == {"search_designs","get_design","get_design_prompt","get_design_tokens","get_reference","get_reference_preview","get_design_evidence","get_design_kit","list_design_kits","list_collections"}
        found = tool("search_designs", {"query":"서울"})["result"]["structuredContent"]["designs"]
        expected_ids = [approved["id"]] if expect is None else expect
        assert [item["id"] for item in found] == expected_ids
        if not expected_ids:
            denied_design = tool("get_design", {"id": approved["id"]})
            assert "error" in denied_design or denied_design.get("result", {}).get("isError")
            assert tool("list_collections", {})["result"]["structuredContent"]["collections"] == []
            process.stdin.close()
            assert process.wait(timeout=10) == 0
            return
        assert tool("get_design",{"id":approved["id"]})["result"]["structuredContent"]["design"]["revision_id"] == approved["revision"]
        assert tool("get_design_prompt",{"id":approved["id"]})["result"]["structuredContent"]["prompt"] == approved["prompt"]
        assert tool("get_design_tokens",{"id":approved["id"]})["result"]["structuredContent"]["colors"]
        reference = tool("get_reference",{"id":approved["id"]})["result"]["structuredContent"]
        assert reference["has_visual"] and "path" not in reference
        assert tool("list_collections",{})["result"]["structuredContent"]["collections"][0]["id"] == collection
        for bad in [hidden["id"],"../library.sqlite3"]:
            response = tool("get_design",{"id":bad})
            assert "error" in response or response.get("result",{}).get("isError")
        denied = tool("delete_design",{"id":approved["id"]})
        assert "error" in denied or denied.get("result",{}).get("isError")
        process.stdin.close()
        assert process.wait(timeout=10) == 0
        assert not process.stdout.read().strip()
    print("PASS MCP handshake, tool listing, scoped reads, invalid ID, mutation denial, clean stdout")


with tempfile.TemporaryDirectory(prefix="oyd-verify-") as raw:
    temp = Path(raw)
    library = temp / "library"
    hidden = run(library, "import", ROOT/"fixtures/ochre.png")
    collection = run(library, "collection", "서울 studio")["id"]
    korean_file = temp / "서울 디자인.png"
    shutil.copyfile(ROOT/"fixtures/forma.png", korean_file)
    approved = run(library, "import", korean_file)
    approved = run(library, "assign", approved["id"], collection)
    approved = run(library, "analyze", approved["id"], "--provider", "manual", "--summary", "Product hierarchy", "--prompt", "Use a clear product hierarchy.")
    assert run(library,"search","디자인")[0]["id"] == approved["id"]
    assert run(library,"search","디")[0]["id"] == approved["id"]
    assert run(library,"show",approved["id"])["revision"] == approved["revision"]
    print("PASS CLI import, Korean trigram and short search, cross-process revision persistence")

    worker = ROOT / "workers/web-capture/capture.mjs"
    expected = {"botanical":"rgb(238, 233, 216)", "forma":"rgb(231, 229, 220)", "after":"rgb(23, 27, 25)"}
    for fixture, color in expected.items():
        flags = ["--mobile"] if fixture=="forma" else []
        browser = run(library,"capture-fixture",fixture,"--node",NODE,"--worker",worker,*flags)
        assert (browser["width"],browser["height"]) == ((390,844) if flags else (1440,900))
        styles = browser["evidence"]["styles"]
        assert styles[0]["computed"]["backgroundColor"] == color
        assert styles[0]["computed"]["padding"] == "36px"
        assert styles[0]["computed"]["fontFamily"] == "Arial"
        revision = run(library,"analyze",browser["id"],"--provider","fixture")
        assert revision["origin"] == "fixture"
        exported = temp / f"{fixture}.md"
        run(library,"export",browser["id"],"--format","design-md","--out",exported)
        assert "Revision origin: fixture" in exported.read_text()
        run(library,"export",browser["id"],"--format","design-md","--out",exported,expected=1)
    assert "Unknown offline fixture" in run(library,"capture-fixture","https://example.com","--node",NODE,"--worker",worker,expected=1)
    failed = run(library,"capture-fixture","forma","--node",NODE,"--worker",temp/"missing-worker.mjs",expected=1)
    assert "capture failed" in failed
    assert run(library,"show",approved["id"])["revision"] == approved["revision"]
    print("PASS 3 offline Chromium captures, 9 CSS assertions, viewport, fixture revisions, export, invalid URL, worker failure")

    image_analysis=run(library,"analyze",hidden["id"],"--provider","fixture")
    assert image_analysis["origin"]=="fixture"
    prompt_file=temp/"image-prompt.txt"
    run(library,"export",hidden["id"],"--format","prompt","--out",prompt_file)
    assert "composition" in prompt_file.read_text()
    pack=temp/"pack"
    run(library,"export",approved["id"],"--format","pack","--out",pack)
    imported=run(temp/"pack-library","import-pack",pack)
    assert imported["prompt"]==approved["prompt"] and imported["palette"]==approved["palette"]
    revision_data=(pack/"design.json").read_text()
    (pack/"design.json").write_text(revision_data+" ")
    run(temp/"pack-library","import-pack",pack,expected=1)
    backup=temp/"backup"
    restored=temp/"restored"
    run(library,"backup",backup)
    run(restored,"restore",backup)
    assert run(restored,"show",approved["id"])==run(library,"show",approved["id"])
    run(restored,"restore",backup,expected=1)
    print("PASS image prompt, Design Pack round trip, tamper rejection, backup/restore, destination collision")
    run(library, "share", collection)
    mcp(library,collection,approved,hidden)
    log = (library / "mcp-access.log").read_text()
    assert '"tool":"search_designs"' in log and '"tool":"get"' in log
    run(library, "unshare", collection)
    mcp(library, collection, approved, hidden, expect=[])
    print("PASS shared collection reads, access log, and unshare denial")

    def native(message):
        data = json.dumps(message).encode()
        payload = len(data).to_bytes(4, "little") + data
        env = os.environ.copy()
        env["OYD_LIBRARY"] = str(library.resolve())
        result = subprocess.run(
            [str(BIN / "oyd-host")],
            input=payload,
            capture_output=True,
            env=env,
            timeout=20,
        )
        assert result.returncode == 0, result.stderr
        size = int.from_bytes(result.stdout[:4], "little")
        return json.loads(result.stdout[4:4 + size])

    listed = native({"version": 1, "op": "collections"})
    assert listed["ok"] and any(item["id"] == collection for item in listed["collections"])
    png = base64.b64encode((ROOT / "fixtures/forma.png").read_bytes()).decode()
    saved = native({
        "version": 1,
        "op": "capture",
        "url": "https://example.com/editorial",
        "title": "Editorial",
        "png_base64": png,
        "viewport": {"width": 1280, "height": 800},
        "measurements": [{"element": "h1", "fontSize": "40px", "cookie": "no"}],
    })
    assert saved["ok"] is False
    saved = native({
        "version": 1,
        "op": "capture",
        "url": "https://example.com/editorial",
        "title": "Editorial",
        "png_base64": png,
        "viewport": {"width": 1280, "height": 800},
    })
    assert saved["ok"]
    shown = run(library, "show", saved["id"])
    assert shown["evidence"]["capture"] == "browser" and shown["revision"] is None
    refused = native({
        "version": 1,
        "op": "capture",
        "url": "chrome://newtab",
        "title": "Browser page",
        "png_base64": png,
    })
    assert refused["ok"] is False
    print("PASS native capture host save, secret rejection, and internal URL rejection")
