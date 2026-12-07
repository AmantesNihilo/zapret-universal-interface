import type { FlowsealAxis, FlowsealOptions, ZapretEngine } from "$lib/api/types";

export const flowsealDefaults: FlowsealOptions = {
    gameFilter: "disabled", tcpPorts: "1024-65535", udpPorts: "1024-65535",
    ipSet: "none", youtubeWs: "disorder", discordFake: "", gameFake: ""
  };

export function flowsealAxes(engine: ZapretEngine): FlowsealAxis[] {
  return engine === "zapret2"
    ? ["gameFilter", "ipSet", "youtubeWs", "discordFake", "gameFake"]
    : ["gameFilter", "ipSet", "discordFake", "gameFake"];
}

export function flowsealVariantCount(options: FlowsealOptions, axes: FlowsealAxis[], fileCount: number) {
  const gameFakeCount = axes.includes("gameFake") ? fileCount + 1 : 1;
  const gameCount = axes.includes("gameFilter")
    ? 2 + 2 * gameFakeCount
    : options.gameFilter === "udp" || options.gameFilter === "all" ? gameFakeCount : 1;
  return gameCount
    * (axes.includes("ipSet") ? 3 : 1)
    * (axes.includes("youtubeWs") ? 4 : 1)
    * (axes.includes("discordFake") ? fileCount + 1 : 1);
}
