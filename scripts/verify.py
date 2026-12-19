"""Run from a trusted checkout. Python 3, Rust, Git and Clippy required."""
from pathlib import Path
from itertools import product
import json, os, subprocess as sp, tempfile
root=Path(__file__).resolve().parents[1]
os.chdir(root)
if not __debug__: raise RuntimeError("Run without -O")
def run(*cmd,**kwargs):
    p=sp.run(cmd,capture_output=True,timeout=240,**kwargs)
    if p.returncode: raise RuntimeError((cmd,p.stdout[-1200:],p.stderr[-1200:]))
    return p.stdout.decode()
def cargo(command, features,*extra):
    return run("cargo",command,"--locked",*features,*extra)
run("cargo","fmt","--check")
profiles=[list(k for k,b in zip(["security","git","json","cli"],bits) if b) for bits in product([False,True],repeat=4)]
profiles.extend([["developer"],["full"],["default"]])
for names in profiles:
    flags=["--no-default-features"]
    if names: flags+=["--features",",".join(names)]
    if names==["default"]:flags=[]
    active=set(names)
    if "full" in active: active.update(["developer","security","cli"])
    if "developer" in active:active.update(["git","json"])
    if "default" in active:active.update(["git","security","cli"])
    cargo("clippy",flags,"--all-targets","--","-D","warnings")
    build=cargo("build",flags,"--message-format=json")
    artifacts=[json.loads(line) for line in build.splitlines()]
    binaries=[a["executable"] for a in artifacts if a.get("executable") and a["target"]["name"]=="oclunex"]
    assert bool(binaries)==("cli" in active)
    tree=cargo("tree",flags)
    assert ("serde_json" in tree)==("json" in active)
    if "json" not in active: assert len(tree.splitlines())==1
    if binaries:
        exe=binaries[0]
        helptext=run(exe,"--help")
        for cmd,flag in [("review","security"),("git","git"),("cargo","json"),("diagnostic","json")]:
            assert (cmd in helptext.split())==(flag in active)
            if flag not in active:
                p=sp.run([exe,"--json",cmd],input=b"PRIVATE",capture_output=True,timeout=10)
                assert p.returncode==2 and not p.stdout and b'PRIVATE' not in p.stderr
        assert json.loads(run(exe,"--json","metadata","Cargo.toml"))==dict(schema=1,report="metadata",kind="file")
    print("OK",",".join(names) or "core",flush=True)
for names in [[],["security"],["developer"],["full"]]:
    flags=["--no-default-features"]+(["--features",names[0]] if names else [])
    cargo("test",flags)
    print("Tests OK",names or "core",flush=True)
    lib=next(f for line in cargo("build",flags,"--lib","--message-format=json").splitlines() for a in [json.loads(line)] if a.get("target",{}).get("name")=="oclunex" for f in a["filenames"] if f.endswith(".rlib"))
    with tempfile.TemporaryDirectory() as d:
        for module,expr in [("security","oclunex::Report::review(\"x\")"),("developer","oclunex::Report::git(b\"\")"),("developer","oclunex::structured::cargo(b\"\")")]:
            code="fn main(){let _="+expr+";}"
            p=sp.run(["rustc","--edition=2024","--emit=metadata","--out-dir",d,"--extern","oclunex="+lib,"-L","dependency="+str(Path(lib).parent/"deps"),"-"],input=code.encode(),capture_output=True,timeout=20)
            if names in [[module],["full"]]:assert p.returncode==0,p.stderr
            else:assert p.returncode and (b"E0599" in p.stderr or b"E0433" in p.stderr),p.stderr
print("12 consumer compilation checks OK")
cargo("test",["--all-features"],"--release")
cargo("build",["--all-features"])
run("python3","tests/real.py",str(Path(os.getenv("CARGO_TARGET_DIR","target"))/"debug"/"oclunex"))
print("Release and end-to-end checks OK")
