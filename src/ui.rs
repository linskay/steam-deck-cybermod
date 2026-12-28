slint::slint! {
import "assets/oswald.ttf";
import "assets/Cyberpunk_RUS_BY_LYAJKA.ttf";
import "assets/AmazS.T.A.L.K.E.R.v.3.0.ttf";
import "assets/neon.ttf";
// The Slint software renderer does not draw Path. Use stepped corners.
component CutPanel inherits Rectangle {
 in property <color> ink;
 in property <color> edge;
 in property <int> cut: 10;
 Rectangle {y:0px;height:parent.height - root.cut * 1px; background:ink;
   Rectangle{x:0px;width:1px;background:edge;}
   Rectangle{x:parent.width - 1px;width:1px;background:edge;}
   Rectangle{y:0px;height:1px;background:edge;}
 }
 for k in cut: Rectangle { x:k * 1px; y:root.height - (root.cut - k)*1px; width:root.width - k * 1px; height:1px;
   background:k==root.cut - 1 ? root.edge : root.ink;
   Rectangle{x:0px;width:2px;background:root.edge;}
   Rectangle{x:parent.width - 1px;width:1px;background:root.edge;}
 }
}
export component App inherits Window {
 title: "CyberMod";
 preferred-width: 1280px; preferred-height: 800px;
 min-width: 900px; min-height: 600px;
 in property <int> theme;
 property <bool> neon:theme==0;
 property <bool> zone:theme==1;
 property <bool> forest:theme==2;
 property <bool> lab:theme==3;
 property <string> wordmark:zone ? "AmazS.T.A.L.K.E.R.v.3.0" : neon ? "Cyberpunk" : forest ? "Oswald" : "DejaVu Sans";
 property <color> red: #ff5055;
 in property <int> tab;
 in property <int> selected;
 in property <[string]> names;
 in property <[string]> versions;
 in property <string> page;
 in property <string> heading;
 in property <string> info;
 in property <string> status;
 in property <string> action;
 in property <string> stats;
 in property <string> sensors;
 out property <bool> focused: keys.has-focus;
 in property <bool> confirm;
 in property <bool> busy;
 callback input(int);
 property <string> display: zone || forest ? "Oswald" : lab ? "DejaVu Sans" : "Neon Relay";
 property <color> accent: forest ? #fcf4da : lab ? #fffafa : zone ? #f5bf69 : #fcee14;
 property <color> cold: forest ? #ddd4ad : lab ? #ff696d : zone ? #c6d9a8 : #55f4ff;
 property <color> muted: forest ? #cccdbd : lab ? #d1d6dc : zone ? #d1c9af : #bbcad9;
 property <color> panel: forest ? #080f0a77 : lab ? #0a0c11e3 : zone ? #10150fc5 : #060d18b9;
 property <color> line: forest ? #e4dabe40 : lab ? #989aab69 : zone ? #8d916777 : #76daff5c;
 property <length> margin: self.width * 0.044;
 property <length> base: self.height * 0.302;
 property <length> unit: self.height * 0.087;
 property <length> list-width: self.width * 0.446;
 property <length> detail: self.width * 0.525;
 background: #080e12;
 default-font-family: "DejaVu Sans";
 forward-focus: keys;
 keys:=FocusScope {
 key-pressed(event)=>{
 if(event.text==Key.UpArrow){root.input(1);}
 else if(event.text==Key.DownArrow){root.input(2);}
 else if(event.text==Key.LeftArrow || event.text=="q"){root.input(3);}
 else if(event.text==Key.RightArrow || event.text=="e"){root.input(4);}
 else if((event.text==Key.Return || event.text==" ") && !event.repeat){root.input(5);}
 else if(event.text==Key.Escape){root.input(6);}
 else if(event.text=="r"){root.input(7);}
 else {return reject;}
 return accept;
 }
 }
 Image {source:forest ? @image-url("assets/forest.jpg") : lab ? @image-url("assets/umbrella.jpg") : zone ? @image-url("assets/stalker.jpg") : @image-url("assets/cyberpunk.jpg");width:100%;height:100%;image-fit:cover;}
 Rectangle {background:@linear-gradient(90deg, #0408118a 0%, #04081144 47%, #04081109 84%);}
 Rectangle {background:@linear-gradient(180deg, #0307098a 0%, #03070900 32%, #03070949 54%, #03070aef 94%);}
 if zone: Rectangle {
   for i in 145: Rectangle { y:i * 6px; height:1px; background:#0a0a091a; }
 }
 if neon: Rectangle {
   x:0px; y:root.height * 0.057; width:root.margin - 15px; height:6px; background:accent;
 }
 Text { x:margin; y:root.height * 0.033; text:forest ? "ДЖЕКСОН   /   ВАЙОМИНГ" : lab ? "UMBRELLA    /    ACCESS TERMINAL" : zone ? "ПДА   /   ЗОНА ОТЧУЖДЕНИЯ" : "NIGHT CITY    /    SYSTEM OS";
   font-family:display;font-size:root.zone ? 16px : 13px;letter-spacing:2px;color:cold; }
 for layer in 2: Text {
   x:margin + (layer == 0 ? 2px : 0px);
   y:root.height * (forest ? 0.048 : zone ? 0.055 : 0.058) + (layer == 0 ? 3px : 0px);
   width:root.width * 0.62;text:forest || lab ? "CYBERMOD" : zone ? "C.Y.B.E.R.M.O.D." : "CYBERMOD";font-family:wordmark;
   font-size:min(root.height * (zone ? 0.103 : 0.092),root.width * 0.076);font-weight:lab ? 800 : 400;letter-spacing:lab ? 5px : forest ? -2px : zone ? 4px : -0.15 * self.font-size;
   color:layer == 0 ? (lab ? #9b1119 : forest || zone ? #191912 : #00ceef) : (lab || forest ? #fffdf6 : zone ? #e9dfbd : #fff013);
 }
 Rectangle { x:root.width - margin - self.width; y:root.height * 0.041;
   width:max(meter.width,extra.width) + 32px; height:root.sensors=="" ? 34px : 55px; background:panel;
   Rectangle{x:0px;width:3px;background:cold;}
   meter:=Text {x:16px;y:8px;text:stats;font-size:14px;color:#f5f6ef;}
   extra:=Text {x:16px;y:30px;text:sensors;color:cold;font-size:13px;}
 }
 for label[i] in ["Подборка","Магазин Decky","Установлено","Архивы ZIP","Настройки"]: Rectangle {
   x:margin + i * (self.width + 3px);y:root.height * 0.194;
   width:min(root.width * 0.146, max(136px,root.width * 0.116));height:root.height * 0.063;
   background:neon ? transparent : forest ? (hit.has-hover ? #faf4db22 : transparent) : lab && i==tab ? #ac1c25 : i==tab ? accent : hit.has-hover ? #424c51ee : panel;
   if neon: CutPanel { width:100%;height:100%; ink:i==root.tab ? root.red : hit.has-hover ? #651c2a : #1d0915ea;edge:i==root.tab ? root.red : #e74950bb; }

   border-radius:zone ? 3px : 0px;
   if !neon: Rectangle {y:parent.height - 2px; height:2px; background:i==root.tab ? root.accent : root.line;}
   Text{text:label;horizontal-alignment:center;vertical-alignment:center;font-family:display;
    font-weight:lab ? 700 : 400;font-size:zone || forest ? 18px : lab ? min(15px,root.width / 79) : min(16px,root.width / 77);color:forest || lab ? #fffaf0 : i==tab ? #101510 : neon ? #ff7778 : #f9f8f2;}
   hit:=TouchArea{clicked=>{root.input(10+i);}}
 }
 for label[i] in names: Rectangle {
   x:margin; y:base + i * unit; width:list-width; height:unit - 5px;
   background:neon ? transparent : forest ? (i==selected ? #dcdac72a : tap.has-hover ? #242f289c : #09100c42) : i==selected ? (zone ? #3d3925ef : #640e19e0) : tap.has-hover ? #333b40ed : panel;
   if neon: CutPanel { width:100%;height:100%; ink:i==root.selected ? #122c39ee : tap.has-hover ? #53162aef : #150914d9; edge:i==root.selected ? root.cold : #d63b50aa; }

   border-width:i==selected && (zone || lab) ? 1px : 0px;border-color:lab ? red : accent;border-radius:zone ? 4px : 0px;
   Rectangle{x:0px;y:0px;width:forest ? 2px : 5px;height:neon ? parent.height - 10px : parent.height;background:i==selected ? (lab ? red : neon ? cold : accent) : transparent;}
   if zone || lab: Rectangle{y:parent.height - 1px;height:1px;background:i==root.selected ? root.accent : root.line;}
   Text{x:18px;text:"0"+(i+1);color:i==selected ? accent : neon ? red : muted;font-size:14px;vertical-alignment:center;height:parent.height;}
   Text{x:56px;width:parent.width - 187px;overflow:elide;text:label;color:i==selected ? accent : #f5f8ee;
     font-family:display;font-weight:lab ? 700 : 400;font-size:zone || forest ? 22px : 19px;vertical-alignment:center;height:parent.height;}
   Text{x:parent.width - 130px;width:112px;overflow:elide;horizontal-alignment:right;text:versions[i];color:lab && i==selected ? #ffe4dc : cold;font-size:15px;vertical-alignment:center;height:parent.height;}
   tap:=TouchArea{clicked=>{root.input(20+i);}}
 }
 Rectangle{
   x:detail;y:root.height * (zone ? 0.431 : 0.477);width:root.width - self.x - margin;height:base + unit * 6 - self.y - 5px;
   background:neon ? transparent : forest ? #0c130cc9 : lab ? #070a0eed : #10160fd9;
   if neon: CutPanel {width:100%;height:100%;ink:#14081aed;edge:root.red;cut:20;}
   if neon: Rectangle{x:0px;y:0px;width:parent.width * 0.35;height:4px;background:root.red;}

   border-radius:zone ? 5px : 0px;
   if !neon: Rectangle{y:0px;height:2px;background:root.cold;}
   Text{x:22px;y:parent.height * 0.046;text:forest ? "ПОЛЕВОЙ ЖУРНАЛ" : lab ? "UMBRELLA   /   FILE" : zone ? "ПДА    /    ДОСЬЕ" : "NET    /    DATABASE";font-family:display;font-size:zone ? 15px : 12px;letter-spacing:2px;color:cold;}
   for n in (forest ? 0 : 14): Rectangle{x:parent.width - 117px + n * 7px;y:parent.height * 0.056;width:zone ? 5px : 3px;height:zone ? 8px : 13px;background:mod(n,4)==0 ? line : cold;}
   Text{x:22px;y:parent.height * 0.128;width:parent.width - 44px;overflow:elide;text:heading;color:accent;font-family:display;font-weight:lab ? 700 : 400;font-size:forest ? 26px : zone ? 30px : 27px;}
   Text{x:22px;y:parent.height * 0.303;width:parent.width - 44px;height:parent.height * 0.425;vertical-alignment:top;wrap:word-wrap;overflow:elide;text:info;color:#f2f2eb;font-size:root.height < 720px ? 14px : 16px;}
   Rectangle{x:22px;y:parent.height * 0.77;height:parent.height * 0.165;width:parent.width - 44px;
     background:neon ? transparent : busy ? line : confirm ? #ff765e : go.has-hover ? cold : lab ? #ae1924 : forest ? #e0dfc8 : accent;
     if neon: CutPanel {width:100%;height:100%;ink:root.busy ? #3a3240 : root.confirm ? root.red : go.has-hover ? root.cold : root.accent;edge:root.confirm ? root.red : root.accent;cut:13;}
     if zone: Rectangle{x:3px;y:3px;width:parent.width - 6px;height:parent.height - 6px;border-color:#312a1980;border-width:1px;border-radius:2px;}
     if lab: Rectangle{x:3px;y:3px;width:parent.width - 6px;height:parent.height - 6px;border-color:#ffcfcf77;border-width:1px;}
border-radius:zone ? 3px : 0px;
     Text{text:busy ? "Подождите…" : action;color:busy ? muted : lab ? #ffffff : #101014;font-family:display;font-weight:lab ? 700 : 400;font-size:zone || forest ? 20px : 17px;horizontal-alignment:center;vertical-alignment:center;}
     go:=TouchArea{clicked=>{root.input(5);}}
   }
 }
 for sym[i] in ["‹","›"]: Rectangle{x:margin + i * 54px;y:root.height * 0.838;height:root.height * 0.05;width:46px;background:nav.has-hover ? line : panel;border-width:1px;border-color:line;
   Text{text:sym;color:accent;horizontal-alignment:center;vertical-alignment:center;font-size:26px;}
   nav:=TouchArea{clicked=>{root.input(8+i);}}}
 Text{x:margin + 119px;y:root.height * 0.838;height:root.height * 0.05;vertical-alignment:center;text:page;color:muted;font-size:15px;}
 Text{x:detail;y:root.height * 0.831;width:root.width - self.x - margin;height:root.height * 0.075;wrap:word-wrap;overflow:elide;text:status;color:confirm ? #ff967e : cold;font-size:15px;}
 Rectangle{x:margin;y:root.height * 0.91;width:root.width - 2 * margin;height:1px;background:line;}
 Text{x:margin;y:root.height * 0.939;text:"↑ ↓   Выбор      ← →   Разделы      A   Открыть      B   Назад      R   Обновить";font-size:root.width < 1020px ? 13px : 15px;color:muted;}
 Text{x:root.width - margin - self.width;y:root.height * 0.928;text:forest ? "THE LAST OF US" : lab ? "UMBRELLA" : zone ? "S.T.A.L.K.E.R." : "CYBERPUNK";color:accent;font-family:wordmark;letter-spacing:neon ? -2px : 2px;font-size:lab ? 18px : forest ? 21px : zone ? 31px : 25px;}
}
}
