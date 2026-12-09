"""Whole-bundle VM fixture with the same callback receiver as native View rendering.

Only widget prototypes, persistence and host I/O are inert. Product classifiers,
request/replay/ack logic, navigation, page/bar/alert callbacks remain shipped code.
"""
import json
import subprocess
from pathlib import Path
from check_full_bundle import APP, fixture

RUNTIME = r'''
use mod.std.assert
use mod.math.*
use mod.review.review_render
let base={}
let host=mod.review_host
let H=mod.hagency let A=mod.review_actions let bundle=mod.review.bundle
A.redraw=fn(){} A.save=fn(){return true}
H.ready=true H.busy=false H.reading=false H.command=nil H.saved_commands=[] H.notice="" H.needs_signin=false
H.session={account:"@manager:test" device:"device" deviceGeneration:2 canAdmitResources:false features:["resource-pool-agents-v1","project-requests-v1","project-setup-v1"]}
H.entry_role="manager" H.entry_choosing=false
let calls=[] let callbacks=[]
host.request=fn(service,args,done){calls.push({service:service args:args}) callbacks.push(done)}
let respond=fn(index,data){callbacks[index]({is_ok:true data:data})}
let find=fn(value,id){
    if !value.is_object(){return nil}
    let {visible=true}=value
    if !visible {return nil}
    for i key child in value {
        if key.to_string()==id {return child}
        let found=find(child,id)
        if found!=nil {return found}
    }
    return nil
}
let texts=[] let rendered=nil
let collect=fn(value){
    if !value.is_object(){return}
    let {text="" visible=true}=value
    if !visible {return}
    if text!="" {texts.push(text)}
    for i key child in value {collect(child)}
}
let has=fn(text){for value in texts {if value==text {return true}} return false}
let button=fn(id){return find(rendered,id)}
let render=fn(){
    texts=[]
    let bar=find(bundle,"page_bar") let alert=find(bundle,"alert_layer") let navigation=find(bundle,"navigation")
    rendered={
        navigation:=review_render(navigation,navigation.on_render)
        page:=review_render(base,A.render_page)
        bar:=review_render(bar,bar.on_render)
        alert:=review_render(alert,alert.on_render)
    }
    collect(rendered)
}
let count=fn(id){
    let total={n:0}
    let visit=fn(value){if !value.is_object(){return} for i key child in value {if key.to_string()==id {total.n=total.n+1} visit(child)}}
    visit(rendered)
    return total.n
}
let request_index=fn(service){
    for i call in calls {if call.service==service {return i}}
    assert(false)
    return -1
}
'''


def run_cases(vm, output, setup, cases, source=None):
    source = source if source is not None else (APP/'bundle/main.splash').read_text()
    output.mkdir(parents=True,exist_ok=True)
    rows=[]
    for language in ['en','zh-CN']:
        bundle=output/(language+'-bundle.splash')
        bundle.write_text(fixture('let Ellipsis=TextOverflow.Ellipsis\n'+source+'\nmod.review_actions=A\nmod.review_host=host\n',language))
        for name,case in cases.items():
            path=output/(language+'-'+name+'.splash')
            path.write_text(RUNTIME+setup+'\n'+case+'\ntrue\n')
            result=subprocess.run([str(vm.resolve()),'bundle',str(bundle),str(path)],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            path.with_suffix('.log').write_text(result.stdout)
            rows.append({'case':name,'language':language,'passed':result.returncode==0})
    (output/'report.json').write_text(json.dumps(rows,indent=2)+'\n')
    print(json.dumps({'passed':sum(row['passed'] for row in rows),'total':len(rows)}))
    return all(row['passed'] for row in rows)
