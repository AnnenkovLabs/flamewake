"""The whole product in the sandbox: a voice, a made-up messenger, the real model.
Run: tests/sandbox/run.sh --plugin plugin/hyprland/flamewake.so python3 tests/whole.py PROGRAM PHRASES OUT [SECONDS]
PROGRAM is the built flamewake, PHRASES a folder with *.wav, then comes a script in SCRIPT: "say late; wait 3; shot a; key 1 1".
"""
import http.server, json, os, pathlib, shutil, subprocess, sys, threading, time

box = pathlib.Path(os.environ["SANDBOX"])
program, phrases, out = map(lambda p: pathlib.Path(p).resolve(), sys.argv[1:4])
out.mkdir(parents=True, exist_ok=True)
real = pathlib.Path(os.environ["REAL_HOME"])
home = pathlib.Path(os.environ["HOME"])
PAGE = """<!doctype html><meta charset=utf8><title>Мессенджер</title><style>*{box-sizing:border-box}body{margin:0;height:100vh;display:flex;font:16px sans-serif;background:#fff;color:#222}
aside{width:200px;background:#f0f2f5}aside div{padding:14px;cursor:pointer}aside .on{background:#d6e6f7}main{flex:1;display:flex;flex-direction:column}header{padding:16px;border-bottom:1px solid #ddd;font-weight:700}
#log{flex:1;padding:14px;overflow:auto}#log p{margin:6px 0;padding:8px 14px;border-radius:12px;background:#eef;width:fit-content;max-width:80%}#log .me{background:#d9fdd3;margin-left:auto}
form{display:flex;border-top:1px solid #ddd}input{flex:1;border:0;outline:0;padding:18px;font:inherit}button{border:0;background:none;color:#2a8bf2;font-size:22px;padding:0 18px}</style>
<aside></aside><main><header></header><div id=log></div><form><input autofocus placeholder="Сообщение..."><button>➤</button></form></main><script>
const chats={"Саша":[["привет, встреча в силе?"],["да, в семь",1],["ты где?"]],"Мама":[["позвони вечером"]],"Команда сайта":[["релиз в пятницу"]]};let now="Мама";
const send=o=>fetch("/e",{method:"POST",body:JSON.stringify(o)}),$=q=>document.querySelector(q);
function draw(){$("aside").replaceChildren(...Object.keys(chats).map(n=>{const d=document.createElement("div");d.innerHTML="<b></b><br><small></small>";d.firstChild.textContent=n;d.lastChild.textContent=chats[n].at(-1)[0];d.className=n==now?"on":"";d.onclick=()=>{now=n;draw();$("input").focus();send({open:n})};return d}));
$("header").textContent=now;$("#log").replaceChildren(...chats[now].map(([t,me])=>{const p=document.createElement("p");p.textContent=t;if(me)p.className="me";return p}))}
$("form").onsubmit=e=>{e.preventDefault();const t=$("input").value;if(!t)return;chats[now].push([t,1]);$("input").value="";draw();send({sent:t,to:now})};
$("input").oninput=e=>send({typed:e.target.value});draw();send({ready:true})</script>"""
start = time.time()
def note(*what):
    print(f"{time.time() - start:7.2f}", *what, flush=True)
class Page(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200); self.send_header("Content-Type", "text/html"); self.end_headers()
        self.wfile.write(PAGE.encode())
    def do_POST(self):
        event = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        seen.append(event); note("page", json.dumps(event, ensure_ascii=False))
        self.send_response(204); self.end_headers()
    def log_message(self, *args): pass
seen = []
server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Page)
threading.Thread(target=server.serve_forever, daemon=True).start()
logs = open(box / "noise.log", "w")
def launch(*args, **kw):
    return subprocess.Popen(list(map(str, args)), stdout=kw.pop("stdout", logs), stderr=logs, **kw)

# A sound server of its own: the real microphone is out of reach.
launch("pipewire"); time.sleep(.4); launch("wireplumber"); time.sleep(.6)
subprocess.run(["pw-cli", "create-node", "adapter", "{ factory.name=support.null-audio-sink node.name=mouth media.class=Audio/Sink audio.position=[MONO] object.linger=true }"], stdout=logs, stderr=logs)
time.sleep(.3)
launch("pw-loopback", "--capture-props=stream.capture.sink=true target.object=mouth node.passive=false", "--playback-props=media.class=Audio/Source node.name=voice node.description=Voice"); time.sleep(.3)

(home / ".config").mkdir(parents=True, exist_ok=True)
(home / ".local/share/flamewake").mkdir(parents=True, exist_ok=True)
if "NOKEY" not in os.environ:
    shutil.copy(real / ".config/flamewake.env", home / ".config/flamewake.env")
    with open(home / ".config/flamewake.env", "a") as f:
        f.write("\nFLAMEWAKE_LANG=ru\nFLAMEWAKE_MET=" + os.environ.get("MET", "1") + "\n" + os.environ.get("SETTINGS", "").replace(";", "\n") + "\n")
(home / ".local/share/flamewake/models").symlink_to(real / ".local/share/flamewake/models")

if "FAKE" in os.environ: subprocess.run(["python3", os.environ["FAKE"], home], check=True)
user = launch(os.environ["SANDBOX_USER"], stdin=subprocess.PIPE, bufsize=0).stdin
launch("google-chrome-stable", "--ozone-platform=wayland", "--no-sandbox", "--no-first-run", "--disable-gpu", "--password-store=basic",
       "--disable-background-networking", f"--user-data-dir={box}/chrome", f"--app=http://127.0.0.1:{server.server_port}/")
while not seen: time.sleep(.1)
launch("foot", "--app-id=user", "bash", "--norc", cwd=home); time.sleep(.8)
app = subprocess.Popen([str(program), *os.environ.get("ARGS", "--quiet").split()], stdout=open(out / "app.log", "w"), stderr=subprocess.STDOUT)
time.sleep(float(os.environ.get("WARM", "4")))
def press(code, down):
    user.write(f"\x02{code} {down}\n".encode())
for step in os.environ["SCRIPT"].split(";"):
    do, *args = step.split()
    note(">", step.strip())
    if do == "say":
        press(97, 1); time.sleep(.15)
        subprocess.run(["pw-play", "--target", "mouth", phrases / f"{args[0]}.wav"], stdout=logs, stderr=logs, timeout=20)
        time.sleep(.1); press(97, 0); note("  key up")
    elif do == "talk": press(97, 1); time.sleep(.15); launch("pw-play", "--target", "mouth", phrases / f"{args[0]}.wav")
    elif do == "quiet": press(97, 0)
    elif do == "wait": time.sleep(float(args[0]))
    elif do == "key": press(args[0], args[1])
    elif do == "click": user.write(f"\x01{args[0]} {args[1]} 272\n".encode())
    elif do == "type": user.write(" ".join(args).encode())
    elif do == "shot": subprocess.run(["grim", out / f"{args[0]}.png"])
    elif do == "shots":
        for i in range(int(args[1])): launch("grim", "-t", "ppm", out / f"{args[0]}{i:02}.ppm"); time.sleep(float(args[2]))
    elif do == "open": launch(program)
    elif do == "run": subprocess.Popen(step.strip()[4:], shell=True, stdout=logs, stderr=logs)
    elif do == "ctl": note(subprocess.run(["hyprctl", *args], capture_output=True, text=True).stdout.strip()[:600])
    elif do == "focus": subprocess.run(["hyprctl", "dispatch", "hl.dsp.focus({window=\"class:" + args[0] + "\"})"], stdout=logs)
note("app", "running" if app.poll() is None else f"EXITED {app.returncode}")
for tape in sorted((home / ".local/share/flamewake/tape").glob("*.jsonl")):
    (out / tape.name).write_text(tape.read_text())
(out / "noise.log").write_text((box / "noise.log").read_text())
user.close()
notes = home / ".local/share/flamewake/memory/notes.md"
if notes.exists(): (out / "notes.md").write_text(notes.read_text())
