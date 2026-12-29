"use strict";
const messages=[];
const window=globalThis;
const MsgBox=s=>messages.push(String(s));
window.external={
    inflateBlock(p){if(!p.fresh||p.tagName!=="P")throw Error("Ожидался новый пустой абзац");p.freshEmpty=true;},
    BeginUndoUnit(){}, EndUndoUnit(){}, GetNBSP(){return "\u00a0";},
    SetStatusBarText:MsgBox, MsgBox, getNBSP(){return "\u00a0";}
};
window.alert=MsgBox;
const esc=s=>String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;").replace(/>/g,"&gt;");
const nodes=[];
const attrText=s=>esc(s).replace(/"/g,"&quot;");
function prefixOf(n){
    for(;n;n=n.parentNode)if(n.rawOpen && n.rawOpen.startsWith("<"))return (n.rawOpen.match(/^<([\w.-]+:)/)||[])[1]||"";
    return "";
}
const validId=s=>/^\d/.test(s)?"sec-"+s:s;
const linkTarget=s=>/^#\d/.test(s)?"#"+validId(s.slice(1)):s;
function createTextNode(s){
    const c=build(["#text","",{},esc(String(s)),"",String(s)],null);
    c.fresh=true;return c;
}
function createElement(name){
    const type=String(name).toUpperCase();
    if(!["DIV","P","A","STRONG","EM"].includes(type))throw Error("HTML-панель требует адаптации. Элемент "+type);
    const n=build([type,"",{},"","",[]],null);n.fresh=true;
    Object.defineProperty(n,"style",{get:unsupportedDialog});return n;
}
function matchesSelector(n, selector){
    selector=String(selector).trim();
    if(!selector)return false;
    if(selector.startsWith('#'))return n.id===selector.slice(1);
    const attr=selector.match(/^([^\[.]*)\[([^=\]]+)(?:=["']?([^\]"']+)["']?)?\]$/);
    if(attr){return (!attr[1]||matchesSelector(n,attr[1]))&&n.hasAttribute(attr[2])&&(!attr[3]||n.getAttribute(attr[2])===attr[3]);}
    const parts=selector.split('.');
    const tag=parts[0];
    return (!tag||tag==='*'||n.nodeName===tag.toUpperCase()) && parts.slice(1).every(c=>n.className.split(/\s+/).includes(c));
}
function selectAll(root,selector){
    return [root,...root.getElementsByTagName('*')].filter(n=>matchesSelector(n,selector));
}

function build(item,parentNode){
    const [tag,cls,attrs,open,close,content]=item;
    let value=tag==="#text"?content:null;
    const node={
        rawOpen:open,rawOnly:tag==="#text" && (open.startsWith("<!--") || open.startsWith("<?")),parentNode, nodeName:tag,tagName:tag,nodeType:tag==="#text"?3:1,className:cls,newAttrs:{},
        childNodes:[],get children(){return this.childNodes.filter(n=>n.nodeType===1)},
        get parentElement(){return this.parentNode},
        get firstElementChild(){return this.children[0]||null},
        get lastElementChild(){return this.children.at(-1)||null},
        get nextElementSibling(){let n=this.nextSibling;while(n&&n.nodeType!==1)n=n.nextSibling;return n},
        get previousElementSibling(){let n=this.previousSibling;while(n&&n.nodeType!==1)n=n.previousSibling;return n},
        hasAttribute(name){return Object.hasOwn(attrs,name)},
        contains(other){for(let n=other;n;n=n.parentNode)if(n===this)return true;return false},
        getElementsByClassName(name){return this.getElementsByTagName("*").filter(n=>n.className.split(/\s+/).includes(name))},
        get firstChild(){return this.childNodes[0]||null},
        get lastChild(){return this.childNodes[this.childNodes.length-1]||null},
        get nextSibling(){return this.parentNode?this.parentNode.childNodes[this.parentNode.childNodes.indexOf(this)+1]||null:null},
        get previousSibling(){return this.parentNode?this.parentNode.childNodes[this.parentNode.childNodes.indexOf(this)-1]||null:null},
        getElementsByTagName(name){
            const result=[];name=name.toUpperCase();
            const visit=n=>n.children.forEach(c=>{if(c.nodeName===name||name==="*")result.push(c);visit(c)});
            visit(this);return result;
        },
        getAttribute(k){if(k==="class"||k==="className")return this.className;return Object.hasOwn(attrs,k)?attrs[k]:k==="id"?"":null;},
        get id(){return attrs.id||""},get href(){return attrs.href||""},
        get outerHTML(){return this.xml()},
        get classList(){return {contains:c=>this.className.split(/\s+/).includes(c),add:c=>{this.className=(this.className+' '+c).trim()},remove:c=>{this.className=this.className.split(/\s+/).filter(x=>x&&x!==c).join('')}}},
        querySelectorAll(selector){return selectAll(this,selector)},
        querySelector(selector){return this.querySelectorAll(selector)[0]||null},
        setAttribute(k,v){
            v=String(v);
            if(k==="id"){attrs.id=v;this.newId=true;this.dropId=false;}
            else if(k==="href"&&tag==="A"){attrs.href=v;this.newHref=true;}
            else if(k==="class"||k==="className"){this.className=v;}
            else {attrs[k]=v;this.newAttrs[k]=true;}
        },
        removeAttribute(k){
            if(k==="id"){delete attrs.id;this.dropId=true}
            else if(k==="class"||k==="className"){this.className=""}
            else {delete attrs[k];delete this.newAttrs[k];}
        },
        removeNode(deep){
            const a=this.parentNode.childNodes;
            const children=deep?[]:this.childNodes;
            children.forEach(c=>c.parentNode=this.parentNode);
            a.splice(a.indexOf(this),1,...children);
        },
        insertBefore(c,ref){
            if(!c.fresh||c.parentNode||c.contains(this)||(!this.fresh&&!close))throw Error("Недопустимая вставка в "+this.nodeName);
            const at=ref==null?this.childNodes.length:this.childNodes.indexOf(ref);
            if(at<0)throw Error("Не найден соседний абзац");
            c.parentNode=this;this.childNodes.splice(at,0,c);return c;
        },
        appendChild(c){return this.insertBefore(c,null);},
        removeChild(c){if(c.parentNode!==this)throw Error("Не дочерний узел");c.removeNode(true);c.parentNode=null;return c;},
        get nodeValue(){return value},set nodeValue(v){if(tag!=="#text")throw Error("Ожидался текст");value=String(v)},
        get innerText(){return tag==="#text"?value:this.childNodes.map(n=>n.innerText).join("")},
        set innerText(s){if(this.fresh&&!this.childNodes.length){this.appendChild(createTextNode(s));return;}if(this.children.length||this.childNodes.length!==1)throw Error("Сложная разметка");this.firstChild.nodeValue=s},
        get textContent(){return this.innerText},set textContent(v){this.innerText=v},
        get innerHTML(){return this.childNodes.map(n=>{
            if(n.nodeType===3)return esc(n.nodeValue);
            if(n.tagName==="A")return '<A href="'+attrText(n.href)+'">'+n.innerHTML+'</A>';
            if(n.className==="image")return "<SPAN class=\"image\"></SPAN>";
            if(!["EM","STRONG","SUP","SUB","STRIKE","SPAN"].includes(n.tagName))throw Error("Сложная разметка "+n.tagName);
            return "<"+n.tagName+">"+n.innerHTML+"</"+n.tagName+">";
        }).join("")},
        set innerHTML(v){
            if(this.children.length){
                const parts=String(v).split(/(<[^>]*>)/),before=this.innerHTML.split(/(<[^>]*>)/);
                if(parts.length!==before.length||parts.some((s,i)=>i%2===1&&s!==before[i]))throw Error("Изменение структуры HTML пока не поддерживается");
                let i=0;
                const visit=n=>{for(const child of n.childNodes){
                    if(child.nodeType===3){if(child.rawOnly)throw Error("Вложенный комментарий");
                    child.nodeValue=parts[i].replace(/&nbsp;/g,"\u00a0").replace(/&lt;/g,"<").replace(/&gt;/g,">").replace(/&amp;/g,"&");}
                    else{i+=2;visit(child);i+=2;}
                }};
                visit(this);if(this.innerHTML!==String(v).replace(/&nbsp;/g,"\u00a0"))throw Error("Не удалось сохранить разметку");
                return;
            }
            if(v===this.innerHTML)return;
            if(/[<>]/.test(v))throw Error("Вставка HTML пока не поддерживается");this.innerText=v.replace(/&nbsp;/g,"\u00a0").replace(/&lt;/g,"<").replace(/&gt;/g,">").replace(/&amp;/g,"&")},
        xml(){
            if(tag==="#text")return value===content?open:esc(value);
            let start=open,end=close;
            if(this.fresh){
                const prefix=prefixOf(this.parentNode);
                if(this.freshEmpty){
                    if(this.childNodes.length)throw Error("Пустая строка содержит текст");
                    return "<"+prefix+"empty-line/>\n";
                }
                const local=tag==="DIV"?this.className:tag==="EM"?"emphasis":tag.toLowerCase();
                if(!["title","section","p","a","strong","emphasis","cite","epigraph","annotation"].includes(local))throw Error("Недопустимый элемент "+local);
                start="<"+prefix+local+">";end="</"+prefix+local+">";
            }
            if(this.newId&&!this.dropId){
                start=start.replace(/\s+id\s*=\s*(?:"[^"]*"|'[^']*')/,"").replace(/\/?>$/,m=>' id="'+attrText(validId(this.id))+'"'+m);
            }
            if(this.newHref){
                const href=attrText(linkTarget(this.href));
                const pat=/(\s+[\w.-]+:href\s*=\s*)(?:"[^"]*"|'[^']*')/;
                if(pat.test(start))start=start.replace(pat,(_,k)=>k+'"'+href+'"');
                else start=start.replace(/\/?>$/,m=>' xmlns:fbx="http://www.w3.org/1999/xlink" fbx:href="'+href+'"'+m);
            }
            if(this.dropId)start=start.replace(/\s+id\s*=\s*(?:"[^"]*"|'[^']*')/,"");
            for(const k of Object.keys(this.newAttrs)){
                if(!this.newAttrs[k]||k==="id"||k==="href"||k==="class"||k==="className")continue;
                if(!new RegExp('\\s'+k+'\\s*=').test(start))start=start.replace(/\/?>$/,m=>' '+k+'="'+attrText(attrs[k])+'"'+m);
            }
            if(!this.fresh&&this.className!==cls){
                if(tag!=="P"||this.className!=="")throw Error("Изменение класса не поддерживается");
                start=start.replace(/^<[\w:-]+/,"<p");end="</p>";
            }
            return start+this.childNodes.map(c=>c.xml()).join("")+end;
        }
    };
    nodes.push(node);
    if(tag!=="#text")node.childNodes=content.map(v=>build(v,node));
    return node;
}
const root=build(["DIV","",{id:"fbw_body"},"","",input],null);
// In MSHTML the editable book is followed by other UI nodes. Several
// classic tree walkers stop when they climb back to fbw_body.
const host=build(["BODY","",{},"","",[]],null);
const boundary=build(["#text","",{},"","",""],host);
root.parentNode=host;
host.childNodes=[root,boundary];
function unsupportedDialog(){throw Error("Этот скрипт требует HTML-окно Internet Explorer. Интерактивную панель нужно адаптировать для FB2 Rust.")}
window.showModalDialog=window.showModelessDialog=unsupportedDialog;
const document={body:host,get links(){return root.getElementsByTagName("A")},createElement,createTextNode,getElementsByClassName:n=>root.getElementsByClassName(n),getElementById:id=>nodes.find(n=>n.id===id)||null,getElementsByTagName:n=>root.getElementsByTagName(n),getElementsByName:n=>nodes.filter(v=>v.getAttribute('name')===n),querySelectorAll:n=>selectAll(root,n),querySelector:n=>selectAll(root,n)[0]||null};


// High-level helpers for portable FB2 scripts. No browser APIs required.
window.FBE=Object.freeze({
    version:1,
    message:MsgBox,
    reviewMarkers(marker, clear){MsgBox("@review:"+JSON.stringify({marker,clear}));},
    reviewTables(stage){MsgBox("@review:"+JSON.stringify({stage}));},
    paragraphs(){return root.getElementsByTagName("P").filter(p=>p.className!=="empty-line");},
    sections(){return root.getElementsByTagName("DIV").filter(n=>n.className==="section");},
    links(){return root.getElementsByTagName("A");},
    mapText(callback){
        let changed=0;
        function visit(n,block){
            if(n.nodeType===3){
                if(!block||n.rawOnly)return;
                const next=callback(n.nodeValue,block);
                if(next===undefined||next===n.nodeValue)return;
                if(typeof next!=="string")throw new TypeError("mapText: ожидается строка");
                n.nodeValue=next;changed++;return;
            }
            if(n.nodeName==="P"||n.className==="td"||n.className==="th")block=n;
            for(const child of n.childNodes)visit(child,block);
        }
        visit(root,null);return changed;
    },
    replace(pattern,replacement){return this.mapText(s=>s.replace(pattern,replacement));}
});

