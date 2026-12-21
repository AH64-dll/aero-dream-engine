"""Exercise Tk with the actual project backend. Use a private Xvfb display."""
import os
from pathlib import Path
import sys
import tempfile
import tkinter as tk
from types import SimpleNamespace
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]/"tools"))
from aero_studio import Studio

with tempfile.TemporaryDirectory() as project:
    root=tk.Tk()
    args=SimpleNamespace(binary=Path(sys.argv[1]).resolve(),project=project,input=None,rules=None)
    ui=Studio(root,args)
    root.update()
    assert ui.scene["state"]["area"]=="lullaby"
    if os.environ.get("STUDIO_CAPTURE"):
        from PIL import ImageGrab
        x,y=root.winfo_rootx(),root.winfo_rooty()
        ImageGrab.grab(bbox=(x,y,x+root.winfo_width(),y+root.winfo_height()),
                       xdisplay="").save(os.environ["STUDIO_CAPTURE"])
    with patch("aero_studio.messagebox.askokcancel",return_value=True):
        x,y=ui.xy(-2000,-2400)
        ui.down(SimpleNamespace(x=x,y=y))
        x,y=ui.xy(-2000,-2700)
        ui.motion(SimpleNamespace(x=x,y=y))
        ui.up(None)
        assert ui.lab.rev==2 and ui.z.get()=="-2700"
        ui.value.set("60")
        ui.change_rule()
        assert ui.lab.rev==3
        ui.history("undo")
        assert ui.value.get()=="70"
        ui.reload()
        ui.history("redo")
        assert ui.value.get()=="60"
    ui.verify()
    assert "matched" in ui.status["text"]
    assert "Affects:" in ui.deps_label["text"]
    with patch("aero_studio.simpledialog.askstring",return_value="First toy"):
        ui.bookmark()
    ui.seek(20)
    assert ui.scene["state"]["area"]=="deep-end"
    ui.seek(ui.bookmarks["First toy"])
    assert ui.tick==560
    ui.remove_mark()
    if "--frames" in sys.argv:
        ui.view("Compare")
        root.update()
        assert len(ui.images)==2 and ui.images[0].width()==640
    ui.close()
    print("PASS Studio drag, change rule, undo, restart, redo, replay verification, bookmark, scrub")
