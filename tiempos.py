"""Segundos desde cada push de medida hasta que cada sistema publica su resultado."""
import json
import subprocess
from datetime import datetime
from statistics import median

REPO = "repos/Carlitros20/AutoescuelaAC"


def api(ruta):
    return json.loads(subprocess.check_output(["gh", "api", f"{REPO}/{ruta}"]))


def hora(texto):
    return datetime.fromisoformat(texto.replace("Z", "+00:00"))


def medir(sha):
    """El push es la hora a la que GitHub crea la ejecución de Actions."""
    push = hora(api(f"actions/runs?head_sha={sha}")["workflow_runs"][0]["created_at"])
    tiempos = {}
    for check in api(f"commits/{sha}/check-runs?per_page=100")["check_runs"]:
        trabajo = check["name"].split()[0]
        if trabajo not in ("imagen", "versiones"):
            continue
        clave = (trabajo, check["app"]["slug"])
        if check["conclusion"] != "success":
            print(f"{sha[:7]} {clave}: {check['status']} {check['conclusion']}")
            continue
        segundos = (hora(check["completed_at"]) - push).total_seconds()
        tiempos[clave] = max(segundos, tiempos.get(clave, 0))
    return tiempos


commits = [
    c for c in api("commits?sha=medir-ci&per_page=100")
    if c["commit"]["message"].startswith("Medida ")
]
medidas = {}
for commit in reversed(commits):
    for clave, segundos in medir(commit["sha"]).items():
        medidas.setdefault(clave, []).append(segundos)

for (trabajo, sistema), segundos in sorted(medidas.items()):
    lista = " ".join(f"{s:.0f}" for s in segundos)
    print(f"{trabajo:9} {sistema:15} mediana {median(segundos):.1f} s  ({len(segundos)}) {lista}")
