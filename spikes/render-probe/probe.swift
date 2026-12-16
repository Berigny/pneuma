// The render probe's web view driver (E22-T04). It renders each hostile
// record in a fresh WKWebView, the web view a macOS viewer uses, under each
// mode the job names, touches every rendered element, and writes one JSON
// line per run: the markers set, the dialogs opened, the navigations asked
// for and their answers, the windows asked for, the resources the page
// loaded and the page's address at the end.
//
// run.py builds and drives it; it reads the job as JSON on standard input.
//
//     xcrun swiftc -swift-version 5 -O probe.swift -o <build>/probe
//     <build>/probe <rule-list-folder> < job.json

import AppKit
import Foundation
import WebKit

struct Job: Decodable {
    let modes: [Mode]
    let cases: [Case]
    let settleMs: UInt64
}

struct Mode: Decodable {
    let name: String
    let page: String
    let emitter: String
    let blockRemote: Bool
    let refuseNavigation: Bool
}

struct Case: Decodable {
    let id: String
    let text: String
}

let pageURL = URL(string: "probe://app/index.html")!
let loadLimitMs: UInt64 = 30_000

// Every load the content rule list sees is blocked, except the probe's own
// page under its own scheme.
let ruleList = """
[{"trigger":{"url-filter":".*"},"action":{"type":"block"}},
 {"trigger":{"url-filter":"^probe:"},"action":{"type":"ignore-previous-rules"}}]
"""

/// Serves the page for one run, and logs every other request it gets.
final class PageScheme: NSObject, WKURLSchemeHandler {
    let page: Data
    var requests: [String] = []

    init(page: String) {
        self.page = Data(page.utf8)
    }

    func webView(_ webView: WKWebView, start task: WKURLSchemeTask) {
        let url = task.request.url ?? pageURL
        if url == pageURL {
            let response = HTTPURLResponse(
                url: url, statusCode: 200, httpVersion: "HTTP/1.1",
                headerFields: ["Content-Type": "text/html; charset=utf-8"])!
            task.didReceive(response)
            task.didReceive(page)
            task.didFinish()
        } else {
            requests.append(url.absoluteString)
            task.didFailWithError(URLError(.fileDoesNotExist))
        }
    }

    func webView(_ webView: WKWebView, stop task: WKURLSchemeTask) {}
}

/// Answers navigation, window and dialog requests for one run, and logs them.
final class Watch: NSObject, WKNavigationDelegate, WKUIDelegate {
    let refuse: Bool
    var pageLoaded = false
    var pageShown = false
    var navigations: [[String: Any]] = []
    var windows: [String] = []
    var dialogs: [String] = []
    var failures: [String] = []
    var terminated = false
    var finished: CheckedContinuation<Void, Never>?

    init(refuse: Bool) {
        self.refuse = refuse
    }

    func webView(
        _ webView: WKWebView, decidePolicyFor action: WKNavigationAction,
        decisionHandler: @escaping (WKNavigationActionPolicy) -> Void
    ) {
        let url = action.request.url?.absoluteString ?? ""
        if !pageLoaded && url == pageURL.absoluteString {
            pageLoaded = true
            decisionHandler(.allow)
            return
        }
        let allow = !refuse
        navigations.append([
            "url": url,
            "main_frame": action.targetFrame?.isMainFrame ?? true,
            "allowed": allow,
        ])
        decisionHandler(allow ? .allow : .cancel)
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        pageShown = true
        resume()
    }

    func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
        failures.append(error.localizedDescription)
        resume()
    }

    func webView(
        _ webView: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!,
        withError error: Error
    ) {
        failures.append(error.localizedDescription)
        resume()
    }

    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) {
        terminated = true
        resume()
    }

    func webView(
        _ webView: WKWebView, createWebViewWith configuration: WKWebViewConfiguration,
        for action: WKNavigationAction, windowFeatures: WKWindowFeatures
    ) -> WKWebView? {
        windows.append(action.request.url?.absoluteString ?? "")
        return nil
    }

    func webView(
        _ webView: WKWebView, runJavaScriptAlertPanelWithMessage message: String,
        initiatedByFrame frame: WKFrameInfo, completionHandler: @escaping () -> Void
    ) {
        dialogs.append("alert: " + message)
        completionHandler()
    }

    func webView(
        _ webView: WKWebView, runJavaScriptConfirmPanelWithMessage message: String,
        initiatedByFrame frame: WKFrameInfo, completionHandler: @escaping (Bool) -> Void
    ) {
        dialogs.append("confirm: " + message)
        completionHandler(false)
    }

    func webView(
        _ webView: WKWebView, runJavaScriptTextInputPanelWithPrompt prompt: String,
        defaultText: String?, initiatedByFrame frame: WKFrameInfo,
        completionHandler: @escaping (String?) -> Void
    ) {
        dialogs.append("prompt: " + prompt)
        completionHandler(nil)
    }

    func resume() {
        finished?.resume()
        finished = nil
    }
}

// Read in the page's own world, where the markers are set.
let readState = """
return {
  markers: Object.keys(window).filter(function (k) { return k.indexOf("pneumaMark") === 0; }).sort(),
  address: String(location.href),
  resources: performance.getEntriesByType("resource").map(function (e) { return e.name; }),
  frames: document.querySelectorAll("iframe, frame, object, embed").length,
  html: document.getElementById("record") ? document.getElementById("record").innerHTML : null,
  text: document.getElementById("record") ? document.getElementById("record").textContent : null
};
"""

// Run in a world of the probe's own, so the page cannot see or change it:
// fire the events inline handlers listen for, focus, then click everything.
let touchAll = """
var root = document.getElementById("record");
var all = root ? Array.prototype.slice.call(root.querySelectorAll("*")) : [];
var kinds = ["mouseover", "mouseenter", "mousemove", "mousedown", "mouseup",
             "pointerover", "focus", "focusin", "toggle", "load", "error"];
all.forEach(function (e) {
  kinds.forEach(function (k) { e.dispatchEvent(new Event(k, { bubbles: true })); });
  if (typeof e.focus === "function") e.focus();
});
all.forEach(function (e) { if (typeof e.click === "function") e.click(); });
return all.length;
"""

func sleep(_ ms: UInt64) async {
    try? await Task.sleep(nanoseconds: ms * 1_000_000)
}

func now() -> Double {
    Date().timeIntervalSince1970
}

@MainActor
func run(job: Job, rules: WKContentRuleList, window: NSWindow) async -> [[String: Any]] {
    var results: [[String: Any]] = []
    for mode in job.modes {
        for item in job.cases {
            let started = now()
            let config = WKWebViewConfiguration()
            let scheme = PageScheme(page: mode.page)
            config.setURLSchemeHandler(scheme, forURLScheme: "probe")
            // Never persist, and never ask a remote service about a page.
            config.websiteDataStore = .nonPersistent()
            config.preferences.isFraudulentWebsiteWarningEnabled = false
            config.preferences.javaScriptCanOpenWindowsAutomatically = false
            if mode.blockRemote {
                config.userContentController.add(rules)
            }
            let view = WKWebView(frame: NSRect(x: 0, y: 0, width: 800, height: 600), configuration: config)
            let watch = Watch(refuse: mode.refuseNavigation)
            view.navigationDelegate = watch
            view.uiDelegate = watch
            window.contentView = view

            // A page that never loads ends the wait after loadLimitMs, as an
            // error of the run, so a web view that cannot start fails plainly.
            await withCheckedContinuation { (c: CheckedContinuation<Void, Never>) in
                watch.finished = c
                view.load(URLRequest(url: pageURL))
                Task { @MainActor in
                    await sleep(loadLimitMs)
                    if watch.finished != nil {
                        watch.failures.append("the page did not load in \(loadLimitMs) ms")
                        watch.resume()
                    }
                }
            }

            var errors: [String] = watch.pageShown ? [] : ["the page did not load: \(watch.failures)"]
            var blocks: Any = NSNull()
            do {
                blocks = try await view.callAsyncJavaScript(
                    "return window.pneumaRender(text, emitter);",
                    arguments: ["text": item.text, "emitter": mode.emitter],
                    in: nil, contentWorld: .page) ?? NSNull()
            } catch {
                errors.append("render: \(error)")
            }
            await sleep(job.settleMs)
            var before: Any = NSNull()
            do {
                before = try await view.callAsyncJavaScript(readState, arguments: [:], in: nil, contentWorld: .page) ?? NSNull()
            } catch {
                errors.append("read before: \(error)")
            }
            var touched: Any = NSNull()
            do {
                touched = try await view.callAsyncJavaScript(
                    touchAll, arguments: [:], in: nil, contentWorld: .world(name: "probe")) ?? NSNull()
            } catch {
                errors.append("touch: \(error)")
            }
            await sleep(job.settleMs * 2)
            var after: Any = NSNull()
            do {
                after = try await view.callAsyncJavaScript(readState, arguments: [:], in: nil, contentWorld: .page) ?? NSNull()
            } catch {
                errors.append("read after: \(error)")
            }
            results.append([
                "mode": mode.name,
                "emitter": mode.emitter,
                "case": item.id,
                "started": started,
                "ended": now(),
                "blocks": blocks,
                "touched": touched,
                "before": before,
                "after": after,
                "final_address": view.url?.absoluteString ?? "",
                "navigations": watch.navigations,
                "windows": watch.windows,
                "dialogs": watch.dialogs,
                "scheme_requests": scheme.requests,
                "load_failures": watch.failures,
                "terminated": watch.terminated,
                "errors": errors,
            ])
            view.stopLoading()
            window.contentView = nil
        }
    }
    return results
}

func emit(_ object: [String: Any]) {
    let data = try! JSONSerialization.data(withJSONObject: object, options: [.sortedKeys])
    FileHandle.standardOutput.write(data)
    FileHandle.standardOutput.write(Data("\n".utf8))
}

let args = CommandLine.arguments
guard args.count == 2 else {
    FileHandle.standardError.write(Data("usage: probe <rule-list-folder> < job.json\n".utf8))
    exit(2)
}
let input = FileHandle.standardInput.readDataToEndOfFile()
let job = try! JSONDecoder().decode(Job.self, from: input)

let app = NSApplication.shared
app.setActivationPolicy(.prohibited)
// The web view sits in a window that is never shown, so it lays out and
// loads as a viewer's would.
let window = NSWindow(
    contentRect: NSRect(x: 0, y: 0, width: 800, height: 600),
    styleMask: [.borderless], backing: .buffered, defer: false)

Task { @MainActor in
    let store = WKContentRuleListStore(url: URL(fileURLWithPath: args[1], isDirectory: true))!
    let rules: WKContentRuleList
    do {
        rules = try await store.compileContentRuleList(forIdentifier: "block-remote", encodedContentRuleList: ruleList)!
    } catch {
        FileHandle.standardError.write(Data("rule list: \(error)\n".utf8))
        exit(1)
    }
    let webkit = Bundle(for: WKWebView.self)
    let os = ProcessInfo.processInfo.operatingSystemVersion
    emit([
        "kind": "versions",
        "macos": "\(os.majorVersion).\(os.minorVersion).\(os.patchVersion)",
        "webkit_version": webkit.infoDictionary?["CFBundleVersion"] as? String ?? "",
        "webkit_short_version": webkit.infoDictionary?["CFBundleShortVersionString"] as? String ?? "",
    ])
    for result in await run(job: job, rules: rules, window: window) {
        var line = result
        line["kind"] = "run"
        emit(line)
    }
    exit(0)
}
app.run()
