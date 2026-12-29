slint::slint! {
import "assets/oswald.ttf";
import "assets/LastRough.ttf";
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
// Shared hit targets, with different focus and press treatments per theme.
component Choice inherits Rectangle {
 in property <int> style-id;
 in property <bool> current;
 in property <bool> major;
 in property <bool> danger;
 in property <string> caption;
 in property <string> note;
 callback pick();
 property <bool> lit: current || hit.pressed;
 property <bool> down: hit.pressed;
 property <length> note-space: note=="" ? 0px : 115px;
 property <length> shift: down ? 3px : hit.has-hover && !current ? 5px : 0px;
 animate shift {duration:75ms;}
 if style-id==0: Rectangle {
   if root.lit: CutPanel {
     width:100%;height:100%;cut:14;
     ink:root.down ? #5bfaff : root.danger ? #ff5858 : #360c19ea;
     edge:root.down ? #ffffff : #ff434d;
   }
   if root.lit: Rectangle {
     x:0px;y:0px;height:parent.height - 14px;width:5px;background:#ff4248;
   }
   if root.lit: Rectangle {
     x:parent.width - 64px;y:parent.height - 4px; width:64px;height:4px;background:#ff4248;
   }
   if root.lit: Text {
     x:12px;height:100%;vertical-alignment:center;text:"›";font-size:30px;color:#ff535d;
   }
   Text {
     x:(root.lit ? 34px : 14px) + root.shift;animate x {duration:105ms;}
     height:100%;width:parent.width - self.x - root.note-space - 12px;
     text:root.caption;overflow:elide;vertical-alignment:center;font-family:"Neon Relay";
     font-size:root.major ? min(25px,root.height * 0.49) : min(20px,root.height * 0.44);
     color:root.down || root.danger ? #110b14 : root.lit ? #67ffff : #ff676d;
   }
 }
 if style-id==1: Rectangle {
   if root.lit: Rectangle {
     background:@linear-gradient(90deg, #43240d00 0%, #a4722c77 19%, #55351188 63%, #51382000 100%);
     for n in 2: Rectangle {
       y:n * (parent.height - 1px);height:1px;
       background:@linear-gradient(90deg, #ffc97300 0%, #ffc973bf 29%, #ffc97300 100%);
     }
     for i in 45: Rectangle {
       x:mod(i * 83, 97) * parent.width / 100;
       y:mod(i * 47, 61) * (parent.height - 2px) / 61;
       height:1px;width:mod(i,9) * 2px;background:#1a110b56;
     }
   }
   Text {
     x:20px + root.shift;height:100%;width:parent.width - 38px - root.note-space;
     text:root.caption;overflow:elide;vertical-alignment:center;
     font-family:"Oswald";letter-spacing:root.major ? 1.4px : 0.4px;
     font-size:root.major ? min(32px,root.height * 0.62) : min(24px,root.height * 0.55);
     color:root.down ? #ffffff : root.danger ? #ff7060 : root.lit ? #ffd88c : #d1c7ab;
   }
   if root.lit: Text{x:1px;height:100%;vertical-alignment:center;text:"»";font-size:21px;color:#f5b755;}
 }
 if style-id==2: Rectangle {
   Text {
     x:root.shift; height:100%;width:parent.width - 16px - root.note-space;
     text:root.caption;overflow:elide;vertical-alignment:center;font-family:"Oswald";
     font-size:root.major ? min(32px,root.height * 0.67) : root.lit ? min(27px,root.height * 0.55) : min(23px,root.height * 0.49);
     letter-spacing:root.major ? 0.8px : 0px;
     color:root.danger ? #ff9a86 : root.down ? #d1b998 : root.lit ? #fffef5 : #b2b7ae;
     animate color {duration:150ms;}
   }
   if root.lit: Rectangle {
     x:-17px;width:3px;height:parent.height * 0.54;background:#fffcef;
   }
 }
 if style-id==3: Rectangle {
   if root.lit: Rectangle {
     height:parent.height * 0.84;
     background:@linear-gradient(90deg, #58090b00 0%, #8a1b27b0 10%, #64121b6b 63%, #470b1100 100%);
     for i in 2: Rectangle {
       height:1px;y:i * (parent.height - 1px);
       background:@linear-gradient(90deg, #ff4d5100 0%, #ff7979 15%, #ff4d5100 100%);
     }
     Rectangle{x:12px;width:3px;height:parent.height * 0.6;background:#ff5358;}
   }
   Text {
     x:29px + root.shift;height:100%;width:parent.width - 45px - root.note-space;
     text:root.caption;overflow:elide;vertical-alignment:center;font-family:"DejaVu Sans";
     font-size:root.major ? min(25px,root.height * 0.48) : min(18px,root.height * 0.4);
     letter-spacing:root.major ? 2px : 0.6px;
     color:root.danger || root.down ? #ff9494 : root.lit ? #ffffff : #c8c9cd;
   }
 }
 if note!="": Text {
   x:parent.width - 121px;width:106px;height:100%;horizontal-alignment:right;vertical-alignment:center;
   overflow:elide;text:root.note;font-size:14px;color:root.style-id==0 ? #72dafa : #ddd9c6;
 }
 hit:=TouchArea {clicked=>{root.pick();}}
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
 property <string> wordmark:zone ? "AmazS.T.A.L.K.E.R.v.3.0" : neon ? "Cyberpunk" : forest ? "The Last Of Us Rough" : "DejaVu Sans";
 property <color> red: #ff5055;
 in property <int> menu:0;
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
 Rectangle {background:@linear-gradient(90deg, #020304cb 0%, #020306a6 27%, #02030400 60%);}
 if zone: Rectangle {
   for i in 145: Rectangle { y:i * 6px; height:1px; background:#0a0a091a; }
 }
 if neon: Rectangle {
   x:0px; y:root.height * 0.057; width:root.margin - 15px; height:6px; background:accent;
 }
 Text { x:margin; y:root.height * 0.033; text:forest ? "ДЖЕКСОН   /   ВАЙОМИНГ" : lab ? "UMBRELLA    /    ACCESS TERMINAL" : zone ? "ПДА   /   ЗОНА ОТЧУЖДЕНИЯ" : "NIGHT CITY    /    SYSTEM OS";
   font-family:display;font-size:root.zone ? 16px : 13px;letter-spacing:2px;color:cold; }
 for layer in (lab ? 0 : 2): Text {
   x:margin + (layer == 0 ? 2px : 0px);
   y:root.height * (forest ? 0.048 : zone ? 0.055 : 0.058) + (layer == 0 ? 3px : 0px);
   width:root.width * 0.62;text:zone ? "C.Y.B.E.R.M.O.D." : "CYBERMOD";font-family:wordmark;
   font-size:min(root.height * (forest ? 0.12 : zone ? 0.103 : 0.092),root.width * 0.076);letter-spacing:forest ? 1px : zone ? 4px : -0.15 * self.font-size;
   color:layer == 0 ? (forest || zone ? #191912 : #00ceef) : (forest ? #fffdf6 : zone ? #e9dfbd : #fff013);
 }
 if lab: Image {
   x:margin;y:root.height * 0.082;height:root.height * 0.086;
   source:@image-url("assets/CYBERMOD.png");
 }
 Rectangle { x:root.width - margin - self.width; y:root.height * 0.041;
   width:max(meter.width,extra.width) + 32px; height:root.sensors=="" ? 34px : 55px; background:panel;
   Rectangle{x:0px;width:3px;background:cold;}
   meter:=Text {x:16px;y:8px;text:stats;font-size:14px;color:#f5f6ef;}
   extra:=Text {x:16px;y:30px;text:sensors;color:cold;font-size:13px;}
 }
 if menu>=0: Rectangle {
   for title[i] in ["ПОДБОРКА","МАГАЗИН DECKY","УСТАНОВЛЕНО","АРХИВЫ ZIP","НАСТРОЙКИ","ВЫХОД"]: Choice {
     x:root.forest ? root.width * 0.083 : root.zone ? root.width * 0.067 : root.margin;
     width:root.width * (root.neon ? 0.35 : 0.40);
     height:root.height * (root.forest ? 0.071 : root.zone ? 0.086 : 0.076);
     y:root.height * (root.forest ? 0.36 : root.lab ? 0.32 : root.zone ? 0.255 : 0.29) + i * self.height + (i==5 ? root.height * 0.04 : 0px);
     caption:title;style-id:root.theme;current:i==root.menu;major:true;
     pick=>{root.input(10+i);}
   }
 }
 if menu<0: Rectangle {
 TouchArea{x:root.margin;y:0px;width:root.width * 0.43;height:root.height * 0.18;clicked=>{root.input(6);}}
 for label[i] in ["Подборка","Магазин Decky","Установлено","Архивы ZIP","Настройки"]: Rectangle {
   x:root.margin + i * (self.width + 3px);y:root.height * 0.194;
   width:min(root.width * 0.146, max(136px,root.width * 0.116));height:root.height * 0.063;
   if root.neon && i==root.tab: CutPanel{width:100%;height:100%;ink:#450f1aea;edge:root.red;}
   if !root.neon && i==root.tab: Rectangle {y:parent.height - 2px; height:2px; background:root.lab ? root.red : root.accent;}
   Text{text:label;horizontal-alignment:center;vertical-alignment:center;font-family:root.display;
    font-weight:root.lab ? 700 : 400;font-size:root.zone || root.forest ? 18px : min(15px,root.width / 79);
    color:i==root.tab || hit.has-hover ? (root.neon ? root.cold : root.accent) : root.neon ? #ff7778 : root.muted;}
   hit:=TouchArea{clicked=>{root.input(10+i);}}
 }
 for label[i] in names: Choice {
   x:root.margin;y:root.base + i * root.unit;width:root.list-width;height:root.unit - 4px;
   style-id:root.theme;current:i==root.selected;caption:label;note:root.versions[i];
   pick=>{root.input(20+i);}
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
   Choice {
     x:root.forest ? 40px : 20px;y:parent.height * 0.75;height:parent.height * 0.22;width:parent.width - self.x - 20px;
     style-id:root.theme;current:true;danger:root.confirm;
     caption:root.busy ? "Подождите…" : root.action;
     pick=>{root.input(5);}
   }
 }
 for sym[i] in ["‹","›"]: Rectangle{x:margin + i * 54px;y:root.height * 0.838;height:root.height * 0.05;width:46px;background:nav.has-hover ? line : panel;border-width:1px;border-color:line;
   Text{text:sym;color:accent;horizontal-alignment:center;vertical-alignment:center;font-size:26px;}
   nav:=TouchArea{clicked=>{root.input(8+i);}}}
 Text{x:margin + 119px;y:root.height * 0.838;height:root.height * 0.05;vertical-alignment:center;text:page;color:muted;font-size:15px;}
 Text{x:detail;y:root.height * 0.831;width:root.width - self.x - margin;height:root.height * 0.075;wrap:word-wrap;overflow:elide;text:status;color:confirm ? #ff967e : cold;font-size:15px;}
 }
 Rectangle{x:margin;y:root.height * 0.91;width:root.width - 2 * margin;height:1px;background:line;}
 Text{x:margin;y:root.height * 0.939;text:menu>=0 ? "↑ ↓   Выбор        A   Открыть" : "↑ ↓   Выбор      ← →   Разделы      A   Открыть      B   Назад      R   Обновить";font-size:root.width < 1020px ? 13px : 15px;color:muted;}
 if lab: Image {x:root.width - margin - self.width;y:root.height * 0.935;height:root.height * 0.036;source:@image-url("assets/UMBRELLA.png");}
 if !lab: Text{x:root.width - margin - self.width;y:root.height * 0.928;text:forest ? "THE LAST OF US" : zone ? "S.T.A.L.K.E.R." : "CYBERPUNK";color:accent;font-family:wordmark;letter-spacing:neon ? -2px : 2px;font-size:forest ? 32px : zone ? 31px : 25px;}
}
}
