export const locales = ['zh-cn', 'en'] as const;
export type Locale = typeof locales[number];
export type Text = Record<Locale, string>;

export const b = (en: string, zh: string): Text => ({ en, 'zh-cn': zh });
export const t = (text: Text, lang: Locale): string => text[lang];

export const asset = (path: string): string => {
  const base = import.meta.env.BASE_URL.endsWith('/')
    ? import.meta.env.BASE_URL
    : `${import.meta.env.BASE_URL}/`;
  return `${base}${path.replace(/^\/+/, '')}`;
};

export const url = (lang: Locale, slug = ''): string =>
  asset(`${lang}/${slug ? `${slug.replace(/^\/+|\/+$/g, '')}/` : ''}`);

export const formatChapter = (num: number, lang: Locale): string => {
  const padded = String(num).padStart(2, '0');
  return lang === 'zh-cn' ? `第 ${padded} 章` : `Chapter ${padded}`;
};

export const links = {
  website: 'https://hagency.org/',
  desktopRepo: 'https://github.com/hagency-org/hagency-desktop',
  serverRepo: 'https://github.com/hagency-org/hagency-server',
  releases: 'https://github.com/hagency-org/hagency-desktop/releases',
};

export const bookMeta = {
  version: 'v0.5.0-rc.22',
  updated: '2026-12-08',
  title: b('Hagency Usage & Deployment Docs', 'Hagency 使用与部署文档'),
  shortTitle: b('Usage & Deployment Docs', '使用与部署文档'),
  eyebrow: b('HAGENCY DOCS · v0.5.0-rc.22', 'HAGENCY DOCS · v0.5.0-rc.22'),
  heroTitle: b('Hagency Usage & Deployment Docs', 'Hagency 使用与部署文档'),
  heroSubtitle: b(
    'Pick your deployment or usage mode below, then click any module on the overall architecture diagram to jump straight to its documentation.',
    '先按场景选择你的使用或部署模式，再直接点击下方整体架构图中的任意模块进入对应章节。',
  ),
  heroDescription: b(
    'Complete usage and deployment documentation for Hagency Server and Hagency Desktop v0.5.0-rc.22.',
    'Hagency Server 私有化部署与 Hagency Desktop v0.5.0-rc.22 完整使用与运维文档。',
  ),
};

export type PartId = 'part-1' | 'part-2' | 'part-3' | 'part-4';

export interface PartDef {
  id: PartId;
  number: string;
  color: 'teal' | 'blue' | 'amber';
  title: Text;
  description: Text;
}

export const parts: PartDef[] = [
  {
    id: 'part-1',
    number: '01',
    color: 'teal',
    title: b('Deployment & Setup', '部署指南'),
    description: b(
      'Architecture boundaries, self-hosting Hagency Server, installing Desktop, Pasion auth, and local CLI hosting.',
      '架构职责边界、Hagency Server 自托管部署、Desktop 安装登录与本机 4 大 CLI 托管。',
    ),
  },
  {
    id: 'part-2',
    number: '02',
    color: 'blue',
    title: b('Core Usage', '核心使用'),
    description: b(
      'Create your first personal Agent, set up Agent Spaces with shared folders, 3-layer limits, and daily run controls.',
      '创建首个个人 Agent、配置共享目录 Agent 空间、三层限额审批与日常运行控制。',
    ),
  },
  {
    id: 'part-3',
    number: '03',
    color: 'amber',
    title: b('Team Playbook & Pools', '团队实战与资源池'),
    description: b(
      'End-to-end 5-Agent engineering sprint playbook and cross-user capacity sharing via resource pools.',
      '5 个 Agent 并行完成完整研发的实战剧本，以及资源池发布、准入与跨人申请闭环。',
    ),
  },
  {
    id: 'part-4',
    number: '04',
    color: 'teal',
    title: b('Operations & Reference', '运维排障与速查'),
    description: b(
      'Lifecycle controls, idempotent outage recovery, troubleshooting tree, env vars, and shortcuts.',
      '启停退役生命周期、断网幂等恢复、常见报错分诊树，以及高频入口、环境变量与快捷键。',
    ),
  },
];

export type ModeId = 'local' | 'team' | 'pool' | 'self-hosted';

export interface HagencyMode {
  id: ModeId;
  number: string;
  accent: 'blue' | 'amber' | 'teal';
  category: Text;
  prereq: Text;
  title: Text;
  tagline: Text;
  entrySlug: string;
  cta: Text;
  archNodes: string[];
}

export const hagencyModes: HagencyMode[] = [
  {
    id: 'local',
    number: '01',
    accent: 'blue',
    category: b('USAGE · PERSONAL', '使用模式 · 个人单机'),
    prereq: b('No server deploy', '连已有服务端'),
    title: b('Local Personal Mode', '个人本地模式'),
    tagline: b(
      'Sign in to an existing server, reuse your 4 local CLIs with zero key upload, and drive Agents directly in DM.',
      '连接已有服务端，本机零密钥复用 4 大 CLI，在私聊中 10 分钟跑通个人 Agent。',
    ),
    entrySlug: '05-create-first-agent',
    cta: b('Start Ch 05', '第 05 章'),
    archNodes: ['overview', 'desktop', 'hosting', 'personal-agent', 'run-control'],
  },
  {
    id: 'team',
    number: '02',
    accent: 'amber',
    category: b('USAGE · TEAM', '使用模式 · 团队协作'),
    prereq: b('Shared repo', '共享项目目录'),
    title: b('Multi-Agent Team Mode', '多 Agent 团队协作'),
    tagline: b(
      'Create an Agent Space with a shared repo folder, bind role Agents to rooms, and ship in parallel under quota & approval guardrails.',
      '共享项目目录 + 分工房间，多角色 Agent 并行研发，配三层额度与卡片审批护栏。',
    ),
    entrySlug: '09-multi-agent-team-scenario',
    cta: b('Start Ch 09', '第 09 章'),
    archNodes: ['desktop', 'spaces', 'team-sprint', 'policy', 'hosting', 'run-control', 'recovery'],
  },
  {
    id: 'pool',
    number: '03',
    accent: 'teal',
    category: b('USAGE · SHARING', '使用模式 · 算力共享'),
    prereq: b('No local CLI needed', '协作者免装 CLI'),
    title: b('Resource Pool Mode', '资源池共享模式'),
    tagline: b(
      'Owners publish local CLI capacity with monthly caps and allowlists; teammates request isolated Agents without local CLIs.',
      '资源方发布本机额度与白名单，管理员准入，协作者免装本地 CLI 按额沙箱运行。',
    ),
    entrySlug: '10-resource-pools',
    cta: b('Start Ch 10', '第 10 章'),
    archNodes: ['desktop', 'server', 'policy', 'pools', 'hosting', 'recovery'],
  },
  {
    id: 'self-hosted',
    number: '04',
    accent: 'teal',
    category: b('DEPLOY · ENTERPRISE', '部署模式 · 私有化'),
    prereq: b('Own server & TLS', '需自备服务器与域名'),
    title: b('Enterprise Self-Hosted', '企业自托管模式'),
    tagline: b(
      'Self-host the single-process Rust Hagency Server (Palpo + Pasion + 3 PG DBs + TLS) with full data sovereignty.',
      '自建集成 Rust 服务端（Palpo + Pasion + PostgreSQL 三库 + TLS），数据完全自主掌控。',
    ),
    entrySlug: '02-deploy-server',
    cta: b('Start Ch 02', '第 02 章'),
    archNodes: ['overview', 'server', 'desktop', 'policy', 'pools', 'hosting', 'recovery', 'quick-ref'],
  },
];

export interface ArchNodeDef {
  id: string;
  chapter: string;
  slug: string;
  title: Text;
  sub: Text;
  accent: 'blue' | 'amber' | 'teal' | 'muted';
}

export interface ArchColumnDef {
  id: string;
  badge: Text;
  title: Text;
  accent: 'blue' | 'amber' | 'teal';
  dashed?: boolean;
  nodes: ArchNodeDef[];
}

export const archColumns: ArchColumnDef[] = [
  {
    id: 'client',
    badge: b('LAYER 01 · CLIENT & ROOMS', '交互层 · 客户端与协作房间'),
    title: b('Hagency Desktop & Spaces', '协作入口与多 Agent 房间'),
    accent: 'blue',
    nodes: [
      {
        id: 'desktop',
        chapter: '03',
        slug: '03-install-and-signin',
        title: b('Desktop Client & Pasion Auth', '安装 Desktop 与 Pasion 登录'),
        sub: b('macOS / Win / Source · Multi-account · E2EE', '安装包 / 源码 · 多账号隔离 · E2EE 恢复'),
        accent: 'blue',
      },
      {
        id: 'spaces',
        chapter: '06',
        slug: '06-projects-spaces-rooms',
        title: b('Agent Spaces & Shared Folder', 'Agent 空间、房间与共享目录'),
        sub: b('~/Hagency Projects/ · Room bindings', '建空间开启共享目录 · 房间绑定与成员'),
        accent: 'blue',
      },
      {
        id: 'team-sprint',
        chapter: '09',
        slug: '09-multi-agent-team-scenario',
        title: b('5-Agent Team Sprint Playbook', '5-Agent 并行研发实战剧本'),
        sub: b('Product → Arch → Parallel Dev/QA', '串行锁契约 · 三线并行 · 跨房转交'),
        accent: 'amber',
      },
    ],
  },
  {
    id: 'server-plane',
    badge: b('LAYER 02 · CONTROL PLANE', '控制平面 · 服务端治理与路由'),
    title: b('Hagency Server (Self-Hostable)', 'Hagency Server（可企业自托管）'),
    accent: 'amber',
    nodes: [
      {
        id: 'server',
        chapter: '02',
        slug: '02-deploy-server',
        title: b('Deploy Hagency Server', 'Hagency Server 私有化部署'),
        sub: b('One Rust process · Palpo + Pasion · 3 PG DBs + TLS', '单进程集成 Palpo / Pasion · 三库 + TLS'),
        accent: 'amber',
      },
      {
        id: 'policy',
        chapter: '07',
        slug: '07-quotas-permissions-approvals',
        title: b('3-Layer Quotas & Approval Cards', '三层额度、权限边界与审批卡'),
        sub: b('Agent ∩ Room ∩ Member · Postpaid ledger', '三层叠加限额 · 结构化精确审批'),
        accent: 'amber',
      },
      {
        id: 'pools',
        chapter: '10',
        slug: '10-resource-pools',
        title: b('Shared Resource Pools', '共享算力资源池（发布 · 审批）'),
        sub: b('Inline allowlist · Admission · Sandboxed runs', '内联搜人白名单 · 准入 · 沙箱隔离'),
        accent: 'teal',
      },
    ],
  },
  {
    id: 'local-exec',
    badge: b('LAYER 03 · YOUR COMPUTER', '执行层 · 你的电脑（零密钥上传）'),
    title: b('Local Hosting & Coding CLIs', '本机托管守护与本地执行'),
    accent: 'teal',
    dashed: true,
    nodes: [
      {
        id: 'hosting',
        chapter: '04',
        slug: '04-local-hosting-and-clis',
        title: b('Owner Daemon & 4 Local CLIs', '本机 Hosting 与 4 大本地 CLI'),
        sub: b('Auto-discover Codex · Claude · Octos · agy', '自动发现复用登录态 · 守护进程常驻'),
        accent: 'teal',
      },
      {
        id: 'personal-agent',
        chapter: '05',
        slug: '05-create-first-agent',
        title: b('First Personal Local Agent', '创建并运行个人本地 Agent'),
        sub: b('No Project needed · Direct DM without @', '无需先建项目 · 主人私聊免 @ 直驱'),
        accent: 'teal',
      },
      {
        id: 'run-control',
        chapter: '08',
        slug: '08-daily-agent-collaboration',
        title: b('Run Control, Timers & Export', '运行控制、定时提醒与导出'),
        sub: b('Add mid-run · Stop <7s · Copy / MD / PDF', '运行中追加 · 平滑停止 · 导出 MD/PDF'),
        accent: 'blue',
      },
    ],
  },
];

export const archFooterNodes: ArchNodeDef[] = [
  {
    id: 'overview',
    chapter: '01',
    slug: '01-overview',
    title: b('Architecture & Role Boundaries', '架构概览与本地 / 服务端职责边界'),
    sub: b('Client vs Daemon vs Server · 3 role workspaces', '理清三层分工与管理者 / 资源方 / 管理员视角'),
    accent: 'teal',
  },
  {
    id: 'recovery',
    chapter: '11',
    slug: '11-lifecycle-recovery-troubleshooting',
    title: b('Lifecycle, Recovery & Triage', '启停退役、断网幂等恢复与排障树'),
    sub: b('Pause / Stop / Retire · commandId · 503 fixes', '原请求幂等恢复 · 常见报错快速定位'),
    accent: 'muted',
  },
  {
    id: 'quick-ref',
    chapter: '12',
    slug: '12-quick-reference',
    title: b('Quick Reference & Shortcuts', '场景速查、环境变量与快捷键'),
    sub: b('UI paths · CLI minimums · Env vars & hotkeys', '高频入口、最低版本与隔离环境变量速查'),
    accent: 'muted',
  },
];

export const ui = {
  bookBadge: b('Usage & Deployment', '使用与部署文档'),
  cover: b('Docs Home', '文档首页'),
  deployGuide: b('Deployment', '部署指南'),
  usageGuide: b('Quick Start', '使用入门'),
  startReading: b('Start Deployment', '开始部署'),
  startUsage: b('First Agent Guide', '首个 Agent 入门'),
  quickRef: b('Reference', '速查表'),
  website: b('hagency.org', '官网'),
  chaptersLabel: b('Documentation', '文档目录'),
  onThisPage: b('On this page', '本页目录'),
  flowOverview: b('Workflow diagram', '流程图总览'),
  flowOverviewSub: b(
    'Click any step or arrow to inspect UI entries, commands & tips; scroll below for the full step-by-step guide.',
    '点击节点或连线可查看界面入口、命令与要点；流程图下方为完整操作步骤与说明。',
  ),
  readingTime: b('min', '分钟'),
  previousChapter: b('Previous', '上一章'),
  nextChapter: b('Next', '下一章'),
  search: b('Search docs & flows…', '搜索部署、场景或排障…'),
  searchTitle: b('Search documentation', '搜索文档'),
  searchPlaceholder: b('Search deployment, Agent setup, quotas, errors…', '搜索部署命令、Agent 配置、额度或报错…'),
  searchHint: b('Jump straight to any deployment guide, usage workflow, or troubleshooting entry.', '直达任意部署指南、使用流程或排障条目。'),
  noResults: b('No matching docs. Try “Docker”, “Agent”, “quota”, “Space” or “pool”.', '没有找到匹配内容，试试“Docker”、“Agent”、“额度”、“空间”或“资源池”。'),
  close: b('Close', '关闭'),
  theme: b('Toggle color theme', '切换明暗主题'),
  language: b('Switch to Chinese', '切换到英文'),
  menu: b('Open docs menu', '打开文档目录'),
  skip: b('Skip to content', '跳转到正文'),
  copy: b('Copy', '复制'),
  copied: b('Copied', '已复制'),
  openImage: b('Zoom screenshot', '点击放大查看'),
  original: b('Open original', '打开原图'),
  actual: b('Actual size', '实际大小'),
  fit: b('Fit to width', '适应宽度'),
  loading: b('Loading image…', '正在加载图片…'),
  imageError: b('Could not load image. Open the original file instead.', '图片加载失败，请打开原图查看。'),
  next: b('Next step', '下一步'),
  previous: b('Previous', '上一步'),
  replay: b('Replay', '重新演示'),
  step: b('Step', '步骤'),
  partsTitle: b('All 12 Chapters · Complete Documentation', '全部 12 章完整目录'),
  masterFlowTitle: b('Interactive Workflow & Deployment Map', '全景交互式流程图'),
  screenshotsHeading: b('Interface previews', '界面参考截图'),
  flowFallbackNote: b('Interactive flowchart requires JavaScript. Below are the steps in this workflow:', '交互式流程图需要启用 JavaScript，以下为本流程核心步骤：'),
  footerTagline: b('Open tools. Shared conversations. Human direction.', '开放工具，共同协作，由人掌舵。'),
  footerNote: b(
    'Maintained inside hagency-desktop · Visual language shared with hagency.org · Verified on v0.5.0-rc.22.',
    '维护于 hagency-desktop 仓库 · 沿用 hagency.org 视觉规范 · 基于 v0.5.0-rc.22 实测与部署指南整理。',
  ),
  editOnGithub: b('Source on GitHub', '查看 Markdown 源码'),
  backToCover: b('Back to Docs Home', '返回文档首页'),
};
