#!/usr/bin/env python3
"""Usage: op.py tool '{json}'  |  op.py py file.py"""
import socket, json, sys, os
SOCK=os.environ.get("OPX","/tmp/claude-501/full1.sock")
class C:
    def __init__(s):
        s.s=socket.socket(socket.AF_UNIX); s.s.settimeout(300); s.s.connect(SOCK); s.f=s.s.makefile("rwb"); s.n=0
        s.rpc("initialize",{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}})
        s.f.write(b'{"jsonrpc":"2.0","method":"notifications/initialized"}\n'); s.f.flush()
    def rpc(s,m,p):
        s.n+=1; s.f.write((json.dumps({"jsonrpc":"2.0","id":s.n,"method":m,"params":p})+"\n").encode()); s.f.flush()
        while True:
            r=json.loads(s.f.readline())
            if r.get("id")==s.n: return r
    def call(s,t,**a):
        import time; t0=time.time(); out=s._call(t,**a)
        open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"calls.jsonl"),"a").write(json.dumps({"at":round(t0,1),"took":round(time.time()-t0,2),"tool":t,"args":a,"out":out[:20000]})+"\n"); return out
    def _call(s,t,**a):
        r=s.rpc("tools/call",{"name":t,"arguments":a})
        if "error" in r: return "RPCERR "+json.dumps(r["error"])
        x=r["result"]; txt="\n".join(c.get("text","<image>") for c in x["content"])
        return ("ERR " if x.get("isError") else "")+txt
if __name__=="__main__":
    c=C()
    if sys.argv[1]=="py": print(c.call("python_run",code=open(sys.argv[2]).read()))
    elif sys.argv[1]=="tools":
        for t in c.rpc("tools/list",{})["result"]["tools"]: print(t["name"])
    elif sys.argv[1]=="describe":
        for t in c.rpc("tools/list",{})["result"]["tools"]: print("##",t["name"],"\n"+t.get("description",""),"\n"+json.dumps(t.get("inputSchema",{})),"\n")
    else: print(c.call(sys.argv[1],**json.loads(sys.argv[2] if len(sys.argv)>2 else "{}")))
