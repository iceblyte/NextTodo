// The versions running, and updates: see docs/design/updates.md.

import { ChevronRight, Copy, RefreshCw } from "lucide-react";
import { useEffect, useState } from "react";
import { app } from "../api/http";
import { inLocalMode } from "../local";
import { checkServer, useServerVersions } from "../server-update";
import { useSession } from "../session";
import { ago } from "../domain/dates";
import { useCopy } from "../ui/clipboard";
import { Info } from "../ui/controls";
import { Tip, forUser, useFeedback } from "../ui/feedback";
import { Help, QQ_GROUP, REPOSITORY, SPONSOR } from "../ui/help";
import { Icon } from "../ui/icons";
import { appVersion, check, failureText, install, installKindNow, newer, progressText, restart, useChecked, useChecking, usePending, useProgress, useWorker } from "../updates";
import { Changelog } from "./Changelog";
import { tr } from "../i18n";

export function About() {
  const { snack } = useFeedback();
  const copy = useCopy();
  const pending = usePending();
  const progress = useProgress();
  const { user } = useSession();
  const server = useServerVersions();
  const worker = useWorker();
  const [installed, setInstalled] = useState<string | null>(null);
  const [changelog, setChangelog] = useState(false);
  useEffect(() => {
    appVersion().then(setInstalled, (e) => snack(forUser(tr("读取版本"), e)));
  }, [snack]);
  // However lately it was asked: the server, or the computer connected to (docs/local/lan.md), may have
  // been upgraded since it was told to be older than the app. A server's admin has it in its settings.
  const asks = !!app && !inLocalMode() && !user.is_admin;
  useEffect(() => {
    if (asks) void checkServer({ now: true, latest: false });
  }, [asks]);
  const version = import.meta.env.WEB_VERSION;
  return (
    <>
      <div className="group">
        {app || worker ? (
          // Checks at once, however lately it did.
          <button className="row" onClick={() => void check({ local: user.local, now: true })}>
            <div className="row-inner">
              <span className="folder-main">
                <span>{app ? tr("App 版本") : tr("网页版本")}</span>
                {installed && installed !== version && <span className="folder-sub full">{tr("安装包 {{installed}}", { installed })}</span>}
                <LastCheck />
              </span>
              <span className="row-value">{version}</span>
              <span className="chev">
                <Icon of={RefreshCw} size={16} />
              </span>
            </div>
          </button>
        ) : (
          <Info label={tr("网页版本")} value={version} />
        )}
        {asks && server && newer(version, server.server) && (
          <div className="row">
            <div className="row-inner">
              <span className="folder-main">
                <span>{user.local ? tr("电脑上的版本") : tr("服务器版本")}</span>
                <span className="folder-sub full">{user.local ? tr("比这台设备旧，请更新电脑上的 NextTodo") : tr("比 App 旧，请联系管理员升级服务器")}</span>
              </span>
              <span className="row-value">{server.server}</span>
            </div>
          </div>
        )}
        {pending && (
          <div className="row">
            <div className="row-inner">
              <span className="folder-main">
                <span>{pending.kind === "restart" ? tr("新版本已准备好") : tr("有新版本")}</span>
                <span className="folder-sub">
                  {progress && pending.kind === "apk"
                    ? progressText(progress)
                    : tr("{{version}}，{{v1}}", { version: pending.version, v1: { apk: tr("下载后由系统安装"), restart: tr("重启后生效"), sidestore: tr("在 SideStore 中更新"), sideload: tr("用侧载工具重新安装") }[pending.kind] })}
                </span>
              </span>
              {pending.kind === "apk" && !progress && (
                <button className="text-btn" onClick={() => void install(pending, snack)}>
                  {tr("下载安装")}
                </button>
              )}
              {pending.kind === "restart" && (
                <button className="text-btn" onClick={() => void restart(snack)}>
                  {tr("重启")}
                </button>
              )}
            </div>
          </div>
        )}
        <button className="row" onClick={() => setChangelog(true)}>
          <div className="row-inner">
            <span className="folder-main">
              <span>{tr("更新日志")}</span>
            </span>
            <span className="chev">
              <Icon of={ChevronRight} size={18} />
            </span>
          </div>
        </button>
      </div>
      {changelog && <Changelog onClose={() => setChangelog(false)} />}
      <div className="group">
        <div className="row">
          <div className="row-inner">
            <span className="folder-main">
              <span>{tr("QQ 群")}</span>
              <span className="folder-sub">{tr("反馈和交流")}</span>
            </span>
            <Tip label={tr("复制群号")}>
              <button className="row-value copy-value" onClick={() => copy(QQ_GROUP.number, tr("群号"))}>
                {QQ_GROUP.number}
                <Icon of={Copy} size={16} />
              </button>
            </Tip>
            <a className="text-btn" href={QQ_GROUP.url} target="_blank" rel="noreferrer">
              {tr("加入")}
            </a>
          </div>
        </div>
        <div className="row">
          <div className="row-inner">
            <span className="folder-main">
              <span>GitHub</span>
              <span className="folder-sub">{tr("开源项目，欢迎 Star 支持")}</span>
            </span>
            <a className="text-btn" href={REPOSITORY} target="_blank" rel="noreferrer">
              {tr("打开")}
            </a>
          </div>
        </div>
        <div className="row">
          <div className="row-inner">
            <span className="folder-main">
              <span>{tr("赞助")}</span>
              <span className="folder-sub">{tr("请作者喝杯奶茶")}</span>
            </span>
            <a className="text-btn" href={SPONSOR} target="_blank" rel="noreferrer">
              {tr("打开")}
            </a>
          </div>
        </div>
      </div>
      <p className="help-line">
        <Help to="">{tr("使用教程")}</Help>
      </p>
    </>
  );
}


/** How the last check for updates went, under the app's version: why it failed, also with an update
 * waiting, which the row below shows. */
function LastCheck() {
  const checking = useChecking();
  const checked = useChecked();
  const pending = usePending();
  const progress = useProgress();
  if (app === "desktop" && installKindNow() === "scoop") {
    return <span className="folder-sub full">{tr("由 Scoop 管理，请在终端运行 scoop update nexttodo 更新")}</span>;
  }
  // The desktop app's download, under way while it checks.
  if (progress && !pending) return <span className="folder-sub full">{progressText(progress)}</span>;
  const text = checking
    ? tr("正在检查更新…")
    : !checked
      ? null
      : checked.failure
        ? failureText(tr("检查更新"), checked.failure)
        : pending
          ? null
          : checked.staged
            ? tr("新版本已下载，下次打开时生效")
            : checked.server
              ? tr("已是服务器上的最新版本，{{v1}}检查", { v1: ago(checked.at, new Date()) })
              : tr("已是最新版本，{{v1}}检查", { v1: ago(checked.at, new Date()) });
  return text && <span className="folder-sub full">{text}</span>;
}

