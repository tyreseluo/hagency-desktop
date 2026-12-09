#!/usr/bin/env python3
"""Whole-bundle setup, real workspace roles, pool navigation and diagnostics."""
import argparse
from pathlib import Path
from bundle_fixture import run_cases

SETUP = r'''
H.page="project_setup" H.project_selected={id:"project" managerMxid:"@manager:test" name:"Project with a deliberately long descriptive name for context"}
H.setup_progress={readiness:{projectId:"project" setup:nil administrator:{mxid:"@admin:test"} eligibleAllocation:nil matrixReady:false capacityReady:false canAssignAdministrator:false canBegin:false canConfirm:false canCancel:false canRebase:false blockingReason:"live_reservation_required"} localHistory:false space:nil room:nil pendingCommands:[] failedCommands:[] blocker:nil}
let connection={id:"connection" revision:1 resourceRevision:2 resourceId:"pool" label:"Named server contribution" state:"admitted" verification:{status:"expired"} ownerMxid:"@owner:test" coordinatorMxid:"@owner:test" executorDeviceId:"device" executorGeneration:2 runtime:"codex" capabilities:["coding","documentation"]}
H.selected={contribution:connection request:{id:"request" revision:3 canDecide:false approverMxid:"@admin:test"}}
H.connection_capacity={id:connection.id epoch:0 state:"ready" pool:{publishedTokens:1000000 grantRevision:"revision"}}
'''

CASES = {
    'setup_readonly': '\nrender()\nassert(has(A.t("Project setup","项目设置")))\nassert(has(H.project_selected.name))\nassert(has(A.t("Room creation has not begun","尚未开始创建房间")))\nassert(button("setup_assign") == nil && button("setup_begin") == nil)\nbutton("setup_back").on_click()\nassert(calls[0].service=="hagency.projects.get" && calls[0].args.id=="project")',
    'legacy_assignment_is_hidden': 'H.setup_progress.readiness.canAssignAdministrator=true\nrender()\nassert(button("setup_assign") == nil)\nassert(button("setup_admin_input") == nil)\nassert(button("setup_begin") == nil)',
    'setup_confirmation': 'H.confirm="project_setup" H.setup_confirmation={title:"Update project requirements" detail:"@manager:test"}\nrender()\nassert(has("Update project requirements"))\nassert(button("setup_assign") == nil)\nbutton("setup_confirmation_cancel").on_click()\nassert(H.confirm == "" && H.setup_confirmation == nil)',
    'setup_unknown_saved': 'H.setup_progress.pendingCommands=["original-command"]\nrender()\nbutton("setup_recover").on_click()\nassert(H.confirm=="project_setup" && H.setup_confirmation.service=="hagency.projects.setup.retry" && H.setup_confirmation.args.commandId=="original-command" && calls.len()==0) render() button("setup_confirmation_apply").on_click() assert(calls[0].service=="hagency.projects.setup.retry" && calls[0].args.commandId=="original-command")\nassert(button("setup_begin") == nil)',
    'manager_optional_diagnostics': 'H.page="overview" H.entry_role="manager" render() assert(button("agents")!=nil && button("inbox")==nil && button("servers")==nil && button("connection_project_back")==nil) button("agents").on_click() assert(H.page=="pool_agents" && calls[0].service=="hagency.intent.pending") for call in calls {assert(call.service!="hagency.inbox.decide")}',
    'admin_admission': 'H.page="overview" H.entry_role="admin" H.session.account="@admin:test" H.session.canAdmitResources=true render() assert(button("inbox")!=nil && button("agents")==nil && has(A.t("Admission","加入服务器"))) let admission=H.selected button("inbox").on_click() assert(H.page=="inbox") A.read_cancel() H.selected=admission H.selected.request.canDecide=true connection.state="pending_admission" let i=calls.len() A.decide(true) assert(calls[i].service=="hagency.intent.new") respond(i,{commandId:"admission-original"}) assert(calls[i+1].service=="hagency.inbox.decide" && calls[i+1].args.commandId=="admission-original" && calls[i+1].args.requestId=="request")',
    'owner_pool_stack': 'H.page="action" H.entry_role="owner" H.session.account="@owner:test" H.resource_id="pool" render() assert(has(A.t("Server & Publishing","服务器与发布"))) assert(button("connection_project_back")==nil && button("owner_connection_requests")!=nil) assert(button("sub_back")!=nil && button("verify")==nil) button("revoke").on_click() assert(H.confirm=="revoke" && calls.len()==0) render() button("server_cancel").on_click() assert(H.confirm=="" && calls.len()==0) render() button("sub_back").on_click() assert(H.page=="resource_detail" && H.resource_id=="pool")',
    'owner_optional_diagnostics': 'H.page="action" H.entry_role="owner" H.session.account="@owner:test" H.resource_id="pool" render() assert(button("verify")==nil) button("connection_diagnostics").on_click() render() assert(H.ux.connectionDiagnostics==connection.id && button("verify")!=nil && button("approve")==nil) button("verify").on_click() assert(calls[0].service=="hagency.intent.new") respond(0,{commandId:"verify-original"}) assert(calls[1].service=="hagency.connections.verify" && calls[1].args.commandId=="verify-original" && calls[1].args.contributionId==connection.id)',
}

def main():
    p=argparse.ArgumentParser();p.add_argument('vm',type=Path);p.add_argument('--output',type=Path,required=True);p.add_argument('--source',type=Path);a=p.parse_args()
    raise SystemExit(not run_cases(a.vm,a.output,SETUP,CASES,a.source.read_text() if a.source else None))

if __name__=='__main__':main()
