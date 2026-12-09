#!/usr/bin/env python3
"""Whole-bundle Health & Recovery, alert detail and original-request checks."""
import argparse
from pathlib import Path
from bundle_fixture import run_cases

SETUP = r'''H.entry_role="owner" H.session.account="@owner:test" H.page="health_hub"
let row={id:"alert:original" resourceId:"resource_original" revision:"original_revision" summary:"Resource exceeded its declared ceiling" runbook:"Review commitments" impact:"Existing work remains authorized" recoveryCondition:"Drawn usage falls below the ceiling" status:"open" severity:"warning" occurrences:3 assignee:nil suppressUntil:nil lastSeen:"2026-10-18 00:00:00 UTC" next:["acknowledged","assigned","resolved","suppressed"]}
let page={resourceId:row.resourceId alerts:[row] nextAfter:nil}
let detail={alert:row notes:[{author:"@owner:test" text:"Checked usage" at:"2026-10-18 00:01:00 UTC"}] nextNote:nil}

H.alert_resource=row.resourceId H.alert_id=row.id
H.health.resource=row.resourceId H.health.alerts.filter="all"
H.health.alerts.state="ready" H.health.alerts.items=[row]
H.health.stopped.state="ready" H.health.workspaces.state="ready"
let acked=fn(id){for call in calls {if call.service=="hagency.intent.acknowledge" && call.args.commandId==id {return true}} return false}
'''

CASES = {
    'loading': 'H.busy=true H.health.alerts.state="loading" H.health.alerts.items=[]\nrender()\nassert(!has(A.t("No alerts recorded","没有告警记录")) && button("alerts_next")==nil && !button("alerts_open").enabled)',
    'error': 'H.health.alerts.state="error" H.health.alerts.items=[] H.health.alerts.error="management_unavailable"\nrender()\nassert(has(A.t("Couldn’t load alerts","暂时无法读取告警")) && !has(A.t("No alerts recorded","没有告警记录"))) button("alerts_refresh").on_click() assert(calls[0].service=="hagency.alerts.list")',
    'empty': 'H.health.alerts.items=[]\nrender()\nassert(has(A.t("No alerts recorded","没有告警记录")))',
    'open_detail': '\nrender()\nbutton("alert_open").on_click() assert(calls[0].service=="hagency.alerts.get" && calls[0].args.resourceId==row.resourceId && calls[0].args.id==row.id)',
    'next_page': 'H.health.alerts.next="alert:cursor"\nrender()\nbutton("alerts_next").on_click() assert(calls[0].service=="hagency.alerts.list" && calls[0].args.after=="alert:cursor" && calls[0].args.resourceId==row.resourceId)',
    'filter': '\nrender()\nbutton("alerts_open").on_click() assert(H.health.alerts.filter=="open" && calls[0].service=="hagency.alerts.list" && calls[0].args.status==nil && calls[0].args.after=="")',
    'back_resource': '\nrender()\nbutton("sub_back").on_click() assert(H.page=="resource_detail" && H.resource_id==row.resourceId)',
    'all_actions': 'H.page="resource_alert" H.alert_detail=detail\nrender()\nfor action in A.alert_quick_states(row) {assert(has(A.alert_tile_label(action)))} for action in row.next {A.choose_alert_action(action) assert(H.alert_draft.to==action)} assert(calls.len()==0)',
    'detail': 'H.page="resource_alert" H.alert_detail=detail A.sub_toggle("alert:"+row.id)\nrender()\nassert(has("Checked usage")) button("alert_server_toggle").on_click() render() let about=A.alert_texts(row) assert(has(about.impact) && has(about.runbook) && has(about.recovery))',
    'resolved': 'H.page="resource_alert" H.alert_detail=detail row.status="resolved" row.next=[]\nrender()\nassert(button("alert_choose")==nil && button("alert_save")==nil)',
    'review': 'H.page="resource_alert" H.alert_detail=detail A.choose_alert_action("assigned")\nrender()\nassert(has(A.alert_action("assigned"))) button("alert_note").on_change("  Reviewed  ") button("alert_save").on_click() assert(calls[0].service=="hagency.intent.new") respond(0,{commandId:"alert-original"}) let call=calls[1] assert(call.service=="hagency.alerts.triage" && call.args.commandId=="alert-original" && call.args.id==row.id && call.args.expectedRevision==row.revision && call.args.to=="assigned" && call.args.note=="Reviewed")',
    'cancel': 'H.page="resource_alert" H.alert_detail=detail A.choose_alert_action("suppressed")\nrender()\nbutton("alert_cancel").on_click() assert(H.alert_draft==nil && calls.len()==0)',
    'pending_guard': 'H.page="resource_alert" H.alert_detail=detail A.choose_alert_action("assigned") H.command={service:"original"}\nrender()\nassert(!button("alert_save").enabled) button("alert_save").on_click() assert(calls.len()==0)',
    'note_page': 'H.page="resource_alert" H.alert_detail=detail detail.nextNote=16 A.sub_toggle("alert:"+row.id)\nrender()\nbutton("alert_notes_next").on_click() assert(calls[0].args.afterNote==16 && calls[0].args.id==row.id)',
    'late_list': 'A.open_health_hub(row.resourceId) A.read_cancel() H.page="overview" respond(0,page) assert(H.health.alerts.items.len()==0)',
    'wrong_resource': 'A.open_health_hub(row.resourceId) page.resourceId="other" respond(0,page) assert(H.health.alerts.items.len()==0 && H.health.alerts.state=="error" && H.health.alerts.error=="management_invalid_result")',
    'late_detail': 'A.open_alert(row.resourceId,row.id,0) H.alert_id="other" respond(0,detail) assert(H.alert_detail==nil)',
    'valid_detail': 'A.open_alert(row.resourceId,row.id,0) respond(0,detail) assert(H.alert_detail.alert.id==row.id)',
    'illegal_action': 'H.alert_detail=detail A.choose_alert_action("open") assert(H.alert_draft==nil && calls.len()==0)',
    'stale_draft': 'H.alert_detail=detail A.choose_alert_action("assigned") row.revision="new_observation" A.submit_alert() assert(calls.len()==0 && H.alert_draft==nil && H.notice!="")',
    'busy_guard': 'H.busy=true A.open_alerts(row.resourceId,"",nil) A.open_alert(row.resourceId,row.id,0) assert(calls.len()==0)',
    'unknown_keeps_original': 'H.command={service:"hagency.alerts.triage" args:{commandId:"alert-original" resourceId:row.resourceId id:row.id expectedRevision:row.revision to:"assigned" note:nil}} A.retry_command() assert(calls[0].service=="hagency.alerts.triage" && calls[0].args.commandId=="alert-original") callbacks[0]({is_ok:false error:"management_outcome_unknown"}) assert(H.command.args.commandId=="alert-original" && !acked("alert-original")) A.retry_command() assert(calls[1].args.commandId=="alert-original")',
    'success_ack_and_reload_original': 'H.command={service:"hagency.alerts.triage" args:{commandId:"alert-original" resourceId:row.resourceId id:row.id expectedRevision:row.revision to:"assigned" note:nil}} A.retry_command() respond(0,{resourceId:row.resourceId id:row.id status:"assigned"}) assert(H.command==nil && acked("alert-original")) let i=request_index("hagency.alerts.get") assert(calls[i].args.resourceId==row.resourceId && calls[i].args.id==row.id)',
    'conflict_does_not_replace_request': 'H.command={service:"hagency.alerts.triage" args:{commandId:"alert-original" resourceId:row.resourceId id:row.id expectedRevision:row.revision to:"assigned" note:nil}} A.retry_command() callbacks[0]({is_ok:false error:"management_revision_conflict"}) assert(H.command==nil && acked("alert-original")) for call in calls {assert(call.service!="hagency.intent.new")}',
}

def main():
    p=argparse.ArgumentParser();p.add_argument('vm',type=Path);p.add_argument('--output',type=Path,required=True);a=p.parse_args()
    raise SystemExit(not run_cases(a.vm,a.output,SETUP,CASES))

if __name__=='__main__':main()
