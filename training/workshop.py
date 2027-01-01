"""Fit a teaching model to G1 control bytes. Never modifies the deployed table."""
import os
os.environ.setdefault("CUBLAS_WORKSPACE_CONFIG", ":4096:8")
import hashlib, json, sys
from pathlib import Path
import torch
from torch import nn

root=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root/"tools"))
from table import unpack

def run(out):
    device="cuda" if torch.cuda.is_available() else "cpu"
    torch.manual_seed(1504)
    torch.use_deterministic_algorithms(True)
    torch.set_num_threads(2)
    raw=(root/"assets/packed/Meta-8.bin").read_bytes()
    target=torch.frombuffer(bytearray(unpack(raw)[1]),dtype=torch.uint8).reshape(-1,24).to(device).float()
    # Withhold entire velocity layers across the full keyboard.
    ix=torch.arange(len(target),device=device)
    key,velocity=ix//127,ix%127+1
    test=velocity%7==0
    x=torch.cat((nn.functional.one_hot(key,88).float(),(velocity[:,None]-64)/63),dim=1)
    xfit,yfit=x[~test],target[~test]
    xtest,ytest=x[test],target[test]
    mean=yfit.mean(0)
    scale=yfit.std(0).clamp(min=1)
    y=(yfit-mean)/scale
    def model():
        return nn.Sequential(nn.Linear(89,48),nn.Tanh(),nn.Linear(48,24)).to(device)
    net=model()
    optim=torch.optim.Adam(net.parameters(),lr=.025)
    for _ in range(400):
        optim.zero_grad(set_to_none=True)
        loss=nn.functional.mse_loss(net(xfit),y)
        loss.backward()
        optim.step()
    def mae(pred):
        return (ytest-pred).abs().mean().item()
    with torch.no_grad():
        state={k:v.tolist() for k,v in net.state_dict().items()}
        out.mkdir(parents=True,exist_ok=False)
        path=out/"student.json"
        path.write_text(json.dumps(dict(mean=mean.tolist(),scale=scale.tolist(),state=state),allow_nan=False),encoding="ascii")
        saved=json.loads(path.read_bytes())
        clone=model()
        clone.load_state_dict({k:torch.tensor(v) for k,v in saved["state"].items()})
        controls=clone(xtest)*torch.tensor(saved["scale"],device=device)+torch.tensor(saved["mean"],device=device)
        torch.testing.assert_close(controls,net(xtest)*scale+mean,rtol=0,atol=0)
        baseline=mae(mean)
        score=mae(controls.round().clamp(0,255))
        report=dict(seed=1504,steps=400,train=len(yfit),test=len(ytest),torch=str(torch.__version__),
                    device=torch.cuda.get_device_name() if device=="cuda" else "cpu",
                    table_sha256=hashlib.sha256(raw).hexdigest(),
                    model_sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                    mean_baseline_mae=baseline,held_out_byte_mae=score,reload_exact=True)
        (out/"report.json").write_text(json.dumps(report,indent=2)+"\n",encoding="ascii")
        print(report)
        if not score<baseline:
            raise RuntimeError("Student failed to beat the constant baseline")

if __name__=="__main__":
    run(Path(sys.argv[1]))
