slint::slint! {
export component App inherits Window {
 title: "CyberMod";
 preferred-width: 1280px; preferred-height: 800px;
 min-width: 900px; min-height: 600px;
 in property <bool> zone;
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
 property <color> accent: zone ? #c6d88e : #fcee14;
 property <color> cold: zone ? #e4b46e : #43dff3;
 property <color> muted: zone ? #a7b49c : #97a8bb;
 property <color> panel: zone ? #19231b : #121c2a;
 property <color> line: zone ? #394537 : #273749;
 property <length> margin: self.width * 0.045;
 property <length> base: self.height * 0.205;
 property <length> unit: self.height * 0.097;
 background: zone ? #0e150f : #090f19;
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
 Rectangle {y:0px;height:4px;background:accent;}
 Text {x:margin;y:root.height * 0.032; text:"CYBER";font-size:32px;font-weight:900;color:accent;
 Text {x:parent.width;text:"MOD";font-size:32px;font-weight:900;color:#f2f6f7;}}
 Text {x:margin + 240px; y:root.height * 0.05; visible:root.width>1040px;text:zone ? "ПДА   /   ЗОНА" : "NC   /   NIGHT CITY";color:cold;font-size:14px;letter-spacing:2px;}
 Text {x:root.width - margin - self.width;y:root.height * 0.026;text:stats;font-size:15px;color:muted;}
 Text{x:root.width - margin - self.width;y:root.height * 0.066;text:sensors;color:cold;font-size:13px;}
 for label[i] in ["Подборка","Магазин Decky","Установлено","Архивы ZIP","Настройки"]: Rectangle {
 x:margin + i * self.width;y:root.height * 0.117; width:(root.width - 2 * margin) / 5;height:root.height * 0.06;
 background: i==root.tab ? root.accent : hit.has-hover ? root.line : root.panel;
 Text{text:label;horizontal-alignment:center;vertical-alignment:center;font-weight:700;font-size:16px;color:i==root.tab ? #101510 : #dbe3e7;}
 hit:=TouchArea{clicked=>{root.input(10+i);}}
 }
 for label[i] in names: Rectangle {
 x:margin;y:base + i * unit; width:root.width * 0.49;height:unit - 6px;
 background: i==selected || tap.has-hover ? line : panel;
 border-width:i==selected ? 1px : 0px;border-color:accent;
 Rectangle{x:0px;width:5px;background:i==selected ? accent : transparent;}
 Text{x:19px;text:"0"+(i+1);color:i==selected ? accent : muted;font-size:14px;vertical-alignment:center;height:parent.height;}
 Text{x:61px;width:parent.width - 200px;overflow:elide;text:label;color:#f4f7f7;font-size:19px;font-weight:600;vertical-alignment:center;height:parent.height;}
 Text{x:parent.width - 137px;width:118px;overflow:elide;horizontal-alignment:right;text:versions[i];color:cold;font-size:15px;vertical-alignment:center;height:parent.height;}
 tap:=TouchArea{clicked=>{root.input(20+i);}}
 }
 Rectangle{
 x:root.width * 0.555;y:base;width:root.width - self.x - margin;height:6 * unit - 6px;background:panel;
 Rectangle{y:0px;height:2px;background:cold;}
 Text{x:24px;y:22px;text:zone ? "ПДА   //   АРХИВ" : "NET   //   DATA";font-size:13px;font-weight:700;letter-spacing:2px;color:cold;}
 for n in 14: Rectangle{x:parent.width - 117px + n * 7px;y:22px;width:4px;height:14px;background:mod(n,4)==0 ? line : cold;}
 Text{x:24px;y:parent.height * 0.16;width:parent.width - 48px;overflow:elide;text:heading;color:accent;font-weight:800;font-size:27px;}
 Text{x:24px;y:parent.height * 0.3;width:parent.width - 48px;height:parent.height * 0.45;vertical-alignment:top;wrap:word-wrap;overflow:elide;text:info;color:#dae2df;font-size:17px;}
 Rectangle{x:24px;y:parent.height - 76px;height:52px;width:parent.width - 48px;
 background:busy ? line : confirm ? #ff765e : go.has-hover ? cold : accent;
 Text{text:busy ? "Подождите…" : action;color:busy ? muted : #101014;font-size:17px;font-weight:800;horizontal-alignment:center;vertical-alignment:center;}
 go:=TouchArea{clicked=>{root.input(5);}}
 }
}
 for sym[i] in ["‹","›"]: Rectangle{x:margin + i * 58px;y:root.height * 0.797;height:38px;width:50px;background:nav.has-hover ? root.line : panel;
 Text{text:sym;color:accent;horizontal-alignment:center;vertical-alignment:center;font-size:26px;}
 nav:=TouchArea{clicked=>{root.input(8+i);}}}
 Text{x:margin + 128px;y:root.height * 0.797;height:38px;vertical-alignment:center;text:page;color:muted;font-size:15px;}
 Text{x:root.width * 0.555;y:root.height * 0.797;width:root.width - self.x - margin;height:48px;wrap:word-wrap;overflow:elide;text:status;color:confirm ? #ff967e : cold;font-size:15px;}
 Rectangle{x:margin;y:root.height * 0.89;width:root.width - 2 * margin;height:1px;background:line;}
 Text{x:margin;y:root.height * 0.925;text:"↑ ↓   Выбор      ← →   Разделы      A   Открыть      B   Назад      R   Обновить";font-size:15px;color:muted;}
 Text{x:root.width - margin - self.width;y:root.height * 0.925;text:zone ? "S.T.A.L.K.E.R." : "CYBERPUNK";color:accent;font-weight:700;letter-spacing:2px;font-size:15px;}
}
}
