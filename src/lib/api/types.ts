export type ThemeMode = "dark" | "light" | "oled" | "system";
export type LayoutOrientation = "portrait" | "landscape";
export type MinimizeBehavior = "taskbar" | "tray";
export type AppStatus = "off" | "starting" | "on" | "stopping" | "error";
export type ServiceState = "stopped" | "starting" | "running" | "stopping" | "error";
export type ServiceName = "zapret" | "tg-ws";
export type PresetKind = "bat" | "cmd" | "config" | "unknown";
export type ZapretEngine = "classic" | "zapret2";
export type LogSource = "app" | "zapret" | "tgWs" | "tests";
export type TestMode = "selected" | "all";
export type TestServiceStatus = "passed" | "partial" | "failed";
export type TestRecommendationState = "recommended" | "partial" | "notRecommended";
export type ProbeStatus = "passed" | "failed" | "inconclusive" | "cancelled";
export type ProbeContext = "baseline" | "preset";
export type ProbeChange =
  | "unblocked"
  | "unchangedAvailable"
  | "unchangedBlocked"
  | "regressed"
  | "inconclusive"
  | "notCompared";
export type FailureStage =
  | "process"
  | "dns"
  | "tcp"
  | "tls"
  | "http"
  | "content"
  | "websocket"
  | "quic"
  | "udp"
  | "resource"
  | "internal";
export type ProbeCapability =
  | "webApi"
  | "cdnMedia"
  | "websocket"
  | "udpVoice"
  | "http3"
  | "dns"
  | "transport"
  | "generic";

export type ProbeStepResult = {
  stage: FailureStage;
  status: ProbeStatus;
  latencyMs?: number | null;
  detail: string;
};

export type TestTargetConfig = {
  service: string;
  name: string;
  value: string;
  enabled: boolean;
};

export type FlowsealOptions = {
  gameFilter: "disabled" | "tcp" | "udp" | "all";
  tcpPorts: string;
  udpPorts: string;
  ipSet: "none" | "loaded" | "any";
  youtubeWs: "disabled" | "fake" | "disorder" | "disorder2";
  discordFake: string;
  gameFake: string;
};

export type FlowsealAxis = "gameFilter" | "ipSet" | "youtubeWs" | "discordFake" | "gameFake";

export type FlowsealTestLaunch = {
  options: FlowsealOptions;
  axes: FlowsealAxis[];
};

export type Settings = {
  theme: ThemeMode;
  accent: string;
  customAccent?: string | null;
  language: string;
  layoutOrientation: LayoutOrientation;
  launchMinimized: boolean;
  closeToTray: boolean;
  minimizeBehavior: MinimizeBehavior;
  minimizeDontAsk: boolean;
  startWithWindows: boolean;
  startWithWindowsInTray: boolean;
  autoStartActiveProfileOnLaunch: boolean;
  checkUpdatesOnLaunch: boolean;
  customPresetRoots: string[];
  flowseal?: Partial<Record<ZapretEngine, FlowsealOptions>>;
  testTargets: TestTargetConfig[];
  testTargetsSchema: number;
};

export type Profile = {
  id: string;
  name: string;
  zapretEnabled: boolean;
  zapretEngine: ZapretEngine | null;
  zapretPresetId: string | null;
  tgWsEnabled: boolean;
  tgWsHost: string;
  tgWsPort: number;
  tgWsSecret: string;
  tgWsDcIps: string[];
  tgWsCfProxyEnabled: boolean;
  tgWsCfCustomEnabled: boolean;
  tgWsDefaultDomains: boolean;
  tgWsCfDomains: string[];
  tgWsCfWorkerEnabled: boolean;
  tgWsCfWorkerDomain?: string | null;
  tgWsFrontingDomain?: string | null;
  tgWsCfPriority: boolean;
  tgWsCfBalance: boolean;
  tgWsCfDisableTls: boolean;
  tgWsDirectDcEnabled: boolean;
  tgWsH2Enabled: boolean;
  tgWsBufKb: number;
  tgWsPoolSize: number;
  tgWsVerbose: boolean;
  tgWsLogMaxMb: number;
  tgWsForceTestDc: boolean;
  autostartOnAppLaunch?: boolean;
  notes?: string | null;
};

export type TgWsConnectivityKind = "cfProxy" | "cfWorker";

export type TgWsConnectivityProbe = {
  domain: string;
  dc: number;
  target: string;
  ok: boolean;
  latencyMs?: number | null;
  detail: string;
};

export type TgWsConnectivityReport = {
  kind: TgWsConnectivityKind;
  allOk: boolean;
  probes: TgWsConnectivityProbe[];
};

export type ProfilesFile = {
  activeProfileId: string;
  profiles: Profile[];
};

export type Preset = {
  id: string;
  name: string;
  path: string;
  relativePath: string;
  engine: ZapretEngine;
  kind: PresetKind;
  presetVersion?: string | null;
  favorite: boolean;
  hidden: boolean;
};

export type ServiceStatus = {
  service: ServiceName;
  state: ServiceState;
  pid?: number | null;
  message?: string | null;
  error?: string | null;
};

export type ConflictProcess = {
  image: string;
  pid: number;
  title?: string | null;
};

export type AppState = {
  status: AppStatus;
  activeProfileId: string;
  zapret: ServiceStatus;
  tgWs: ServiceStatus;
  lastError?: string | null;
};

export type LogLine = {
  source: LogSource;
  timestamp: string;
  message: string;
};

export type TestTargetResult = {
  targetId: string;
  service: string;
  label: string;
  url: string;
  ok: boolean;
  probeStatus: ProbeStatus;
  context: ProbeContext;
  change: ProbeChange;
  failureStage?: FailureStage | null;
  reasonCode?: string | null;
  weight: number;
  required: boolean;
  diagnostic: boolean;
  capability: ProbeCapability;
  steps: ProbeStepResult[];
  status?: number | null;
  latencyMs?: number | null;
  finalUrl?: string | null;
  contentType?: string | null;
  negotiatedProtocol?: string | null;
  tlsVersion?: string | null;
  alpn?: string | null;
  bytesRead?: number | null;
  error?: string | null;
};

export type BaselineSnapshot = {
  capturedAt: string;
  networkFingerprint: string;
  passed: number;
  failed: number;
  inconclusive: number;
  targets: TestTargetResult[];
};

export type ServiceTestResult = {
  name: string;
  status: TestServiceStatus;
  ok: number;
  total: number;
  score: number;
  passedWeight: number;
  totalWeight: number;
  inconclusive: number;
  regressions: number;
  errors: string[];
  targets: TestTargetResult[];
};

export type FlowsealTestMode = "standard" | "dpi";

export type FlowsealTestSummary = {
  mode: FlowsealTestMode;
  ok: number;
  failed: number;
  unsupported: number;
  blocked: number;
  pingOk: number;
  pingFailed: number;
};

export type TestResult = {
  flowsealTest?: FlowsealTestSummary;
  flowsealOptions?: FlowsealOptions;
  flowsealCombination?: boolean;
  schemaVersion: number;
  id: string;
  presetId: string;
  presetName: string;
  engine: ZapretEngine;
  presetVersion: string;
  mode: TestMode;
  startedAt: string;
  finishedAt: string;
  cachedAt: string;
  recommendation: TestRecommendationState;
  score: number;
  ok: number;
  total: number;
  passedWeight: number;
  totalWeight: number;
  inconclusive: number;
  regressions: number;
  baseline?: BaselineSnapshot | null;
  processOk: boolean;
  services: ServiceTestResult[];
};

export type TestPhase = "baseline" | "starting" | "warmup" | "checking" | "finishing";

export type TestProgress = {
  testId: string;
  presetId: string;
  presetName: string;
  engine: ZapretEngine;
  presetIndex: number;
  presetCount: number;
  totalChecks: number;
  completedChecks: number;
  passedChecks: number;
  failedChecks: number;
  inconclusiveChecks: number;
  phase: TestPhase;
  currentTarget?: string | null;
};

export type Diagnostics = {
  resourcesPath: string;
  dataPath: string;
  logsPath: string;
  presetCount: number;
  selectedPresetExists: boolean;
  winwsFound: boolean;
  winws2Found: boolean;
  tgWsFound: boolean;
  tgWsEngine: string;
  tgWsEngineVersion: string;
  winwsRunning: boolean;
  winws2Running: boolean;
  tgWsRunning: boolean;
  isAdmin: boolean;
  tgWsPortAvailable: boolean;
  warnings: string[];
};

export type UpdateProgress = {
  phase: "downloading" | "verifying" | "installing";
  downloaded: number;
  total: number;
};

export type UpdateAsset = {
  name: string;
  downloadUrl: string;
  size: number;
  kind: string;
};

export type UpdateCheck = {
  updateAvailable: boolean;
  currentVersion: string;
  latestVersion?: string | null;
  releaseName?: string | null;
  releaseNotes?: string | null;
  releaseUrl?: string | null;
  publishedAt?: string | null;
  distribution: "installed" | "portable" | "development" | string;
  canInstall: boolean;
  installerAsset?: UpdateAsset | null;
  portableAsset?: UpdateAsset | null;
};
