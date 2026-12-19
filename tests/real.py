"""Integration with local Git and Cargo, using synthetic data only."""
import json,subprocess as sp,tempfile,sys
from pathlib import Path
if not __debug__:raise RuntimeError('Run without -O')
exe=Path(sys.argv[1] if len(sys.argv)>1 else 'target/debug/oclunex').resolve()
def project(args,data=b'',code=0):
    p=sp.run([exe,'--json',*args],input=data,capture_output=True,timeout=10)
    assert b'PRIVATE_CANARY' not in p.stdout+p.stderr
    assert p.returncode==code and not (p.stdout if code else p.stderr)
    return json.loads(p.stderr if code else p.stdout)
with tempfile.TemporaryDirectory() as tmp:
    base=Path(tmp)
    def git(*args):
        return sp.run(['git','-c','user.name=Test','-c','user.email=test@example.invalid',
        '-c','commit.gpgsign=false','-c','core.hooksPath=/dev/null',*args],
        cwd=tmp,check=True,capture_output=True).stdout
    git('init')
    f=base/'PRIVATE_CANARY'
    f.write_text('a\n')
    git('add','.')
    git('commit','-m','synthetic')
    f.rename(base/'renamed')
    f2=base/'PRIVATE_CANARY.txt'
    f2.write_bytes(b'changed\nnew\n')
    (base/'binary').write_bytes(b'\x00\x01')
    git('add','.')
    d=git('diff','--cached','--numstat','-z','-M')
    assert project(['git'],d)==dict(schema=1,report='diff',files=3,added=2,removed=0,binary=1)
    assert project(['git'],d[:-1],1)['issue']=='syntax'
    assert project(['metadata',f2])==dict(schema=1,report='metadata',kind='file')
    assert project(['metadata',f],code=1)['issue']=='not_found'
    assert project(['PRIVATE_CANARY'],code=2)['issue']=='arguments'
    assert project(['remote'],b'https://PRIVATE_CANARY@host\n')['transport']=='https'
    assert project(['diagnostic'],b'{"issue":"read","message":"PRIVATE_CANARY"}')['issue']=='read'
    if sys.platform!='win32':
        f.symlink_to(f2)
        assert project(['--support','metadata',f])==dict(schema=1,report='metadata',kind='symlink')
    (base/'Cargo.toml').write_text('[package]\nname="sample"\nversion="0.1.0"\nedition="2024"\n[workspace]\n')
    (base/'src').mkdir()
    for ok,source in [(True,'let private_canary = "PRIVATE_CANARY";'),(False,'let _: u8 = "PRIVATE_CANARY";')]:
        (base/'src/main.rs').write_text('fn main(){'+source+'}')
        p=sp.run(['cargo','check','--offline','--message-format=json'],capture_output=True,cwd=tmp)
        assert (p.returncode==0)==ok and b'PRIVATE_CANARY' in p.stdout
        r=project(['cargo'],p.stdout)
        assert r['success']==ok and r['warnings' if ok else 'errors']>=1
        assert project(['cargo'],p.stdout[:-5],1)['issue']=='syntax'
for text,expected in [(b'12:30 password=PRIVATE_CANARY',True),(b'pwd=PRIVATE_CANARY',True),(b'nonsecret=blue',False)]:
    assert project(['review'],text)['credential_hint']==expected
assert project(['review'],b'a\rb')['controls']
assert not project(['review'],b'a\r\nb')['controls']
for data,issue in [(b'\xff','syntax'),(b'x'*65537,'limit')]:
    assert project(['review'],data,1)['issue']==issue
for args in [['--support','git'],['--json','review'],['metadata'],['remote','PRIVATE_CANARY']]:
    assert project(args,code=2)['issue']=='arguments'
for flags in [[],['--support']]:
    out=project(flags+['diagnostic'],b'{"issue":"read","line":75,"path":"PRIVATE_CANARY"}')
    assert ('line' in out)==bool(flags)
long_path=b'1\t2\t'+b'x'*100000+b'PRIVATE_CANARY'
assert project(['git'],long_path+b'\0')['files']==1
assert project(['git'],long_path,1)['issue']=='syntax'
assert project(['cargo'],b'x'*1048577+b'\n',1)['issue']=='limit'
print('Git, Cargo, privacy and error checks OK')
