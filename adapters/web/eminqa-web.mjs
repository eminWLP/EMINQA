// EminQA Playwright Web Adapter (zero-cost, zero-LLM, uses system Chrome).
// Supports:
//   node eminqa-web.mjs explore --url <url> --out <dir> [--max-pages 12]
//   node eminqa-web.mjs scenario --file <scenario.json> --out <dir> [--base-url <url>]
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { chromium } from 'playwright-core';

const CHROME_PATH = process.env.EMINQA_CHROME_PATH || 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe';

function parseArgs(argv) {
  const mode = argv[2];
  const opts = {};
  for (let i = 3; i < argv.length; i++) {
    const k = argv[i];
    if (k.startsWith('--')) {
      const next = argv[i + 1];
      if (next && !next.startsWith('--')) {
        opts[k.slice(2)] = next;
        i++;
      } else {
        opts[k.slice(2)] = true;
      }
    }
  }
  return { mode, opts };
}

function sha16(str) {
  return crypto.createHash('sha256').update(str).digest('hex').slice(0, 16);
}

function ensureDir(dir) {
  fs.mkdirSync(dir, { recursive: true });
}

async function launchBrowser() {
  if (!fs.existsSync(CHROME_PATH)) {
    throw new Error(`Chrome bulunamadı: ${CHROME_PATH}`);
  }
  return chromium.launch({
    executablePath: CHROME_PATH,
    headless: true,
    args: [
      '--no-sandbox',
      '--disable-gpu',
      '--disable-dev-shm-usage',
      '--disable-extensions',
      '--disable-background-networking',
      '--incognito',
    ],
  });
}

async function isolateContext(context, baseOrigin, allowExternal) {
  await context.route('**/*', (route) => {
    const reqUrl = route.request().url();
    if (reqUrl.startsWith('data:') || reqUrl.startsWith('blob:') || reqUrl.startsWith('about:')) {
      return route.continue();
    }
    try {
      const origin = new URL(reqUrl).origin;
      if (origin === baseOrigin || allowExternal) {
        return route.continue();
      }
      return route.abort('blockedbyclient');
    } catch {
      return route.abort('blockedbyclient');
    }
  });
}

async function runExplore(opts) {
  const startUrl = opts.url;
  const outDir = opts.out || 'web-evidence';
  const maxPages = Number(opts['max-pages'] || 15);
  if (!startUrl) throw new Error('--url zorunludur');

  const normalizedStart = new URL(startUrl).href;
  const baseOrigin = new URL(normalizedStart).origin;
  ensureDir(path.join(outDir, 'screenshots'));

  const browser = await launchBrowser();
  const allowExternal = Boolean(opts['allow-external-network']);
  const context = await browser.newContext({
    viewport: { width: 1280, height: 800 },
    acceptDownloads: false,
    serviceWorkers: 'block',
  });
  await isolateContext(context, baseOrigin, allowExternal);
  const page = await context.newPage();

  const queue = [normalizedStart];
  const visitedUrls = new Set();
  const visitedStates = new Set();
  const stateGraphNodes = [];
  const stateGraphEdges = [];
  const replayTrace = [];
  let controlsTotal = 0;
  let controlsExercised = 0;
  const findings = [];
  const persistenceProbes = [];
  const pages = [];
  const startedAt = new Date().toISOString();
  const t0 = Date.now();

  try {
    while (queue.length > 0 && pages.length < maxPages) {
      const url = queue.shift();
      if (visitedUrls.has(url)) continue;
      visitedUrls.add(url);

      const consoleErrors = [];
      const pageErrors = [];
      const failedRequests = [];

      const onConsole = (msg) => {
        if (msg.type() === 'error') consoleErrors.push(msg.text());
      };
      const onPageError = (err) => pageErrors.push(err.message || String(err));
      const onResponse = (res) => {
        if (res.status() >= 400) {
          failedRequests.push({ url: res.url(), status: res.status() });
        }
      };

      page.on('console', onConsole);
      page.on('pageerror', onPageError);
      page.on('response', onResponse);

      await page.setViewportSize({ width: 1280, height: 800 });
      await page.goto(url, { waitUntil: 'networkidle', timeout: 10000 });
      await page.waitForTimeout(150);

      if (!allowExternal && new URL(page.url()).origin !== baseOrigin) {
        findings.push({
          kind: 'security_external_redirect',
          severity: 'high',
          url,
          detail: `Sayfa izin verilen kaynak dışına yönlendirildi: ${page.url()}`,
          screenshot: null,
        });
        page.off('console', onConsole);
        page.off('pageerror', onPageError);
        page.off('response', onResponse);
        continue;
      }

      const pathname = new URL(url).pathname;
      const slug = pathname === '/' ? 'root' : pathname.replace(/[^a-z0-9]+/gi, '_').replace(/^_|_$/g, '');
      const screenshotDesktop = `screenshots/${slug}.desktop.png`;
      await page.screenshot({ path: path.join(outDir, screenshotDesktop), fullPage: true });

      const domInfo = await page.evaluate(() => {
        const links = Array.from(document.querySelectorAll('a[href]')).map((a) => a.href);
        const buttons = Array.from(document.querySelectorAll('button')).map((b, idx) => ({
          idx,
          text: (b.textContent || '').trim(),
          ariaLabel: b.getAttribute('aria-label') || '',
          disabled: b.disabled,
        }));
        const clickableDivs = Array.from(document.querySelectorAll('div[onclick], span[onclick]')).map((el) => ({
          tag: el.tagName,
          text: (el.textContent || '').trim().slice(0, 60),
          role: el.getAttribute('role'),
          tabindex: el.getAttribute('tabindex'),
        }));
        const text = (document.body.innerText || '').trim();
        return { links, buttons, clickableDivs, text };
      });

      const stateHash = sha16(url + '|' + domInfo.text);
      const isNewState = !visitedStates.has(stateHash);
      visitedStates.add(stateHash);
      if (isNewState) {
        stateGraphNodes.push({
          state_id: stateHash,
          url,
          controls_count: domInfo.buttons.length + domInfo.links.length,
        });
      }
      replayTrace.push({ action: 'goto', url, state_id: stateHash });
      controlsTotal += domInfo.buttons.filter((b) => !b.disabled).length;

      // Enqueue same-origin links
      for (const link of domInfo.links) {
        try {
          const parsed = new URL(link);
          if (parsed.origin === baseOrigin && !visitedUrls.has(parsed.href) && !queue.includes(parsed.href)) {
            queue.push(parsed.href);
          }
        } catch {}
      }

      // Check accessibility issues
      for (const btn of domInfo.buttons) {
        if (!btn.text && !btn.ariaLabel) {
          findings.push({
            kind: 'a11y_empty_button',
            severity: 'medium',
            url,
            detail: `Metinsiz ve aria-label olmayan buton tespit edildi (index ${btn.idx}).`,
            screenshot: screenshotDesktop,
          });
        }
      }
      for (const div of domInfo.clickableDivs) {
        if (!div.role || div.tabindex === null) {
          findings.push({
            kind: 'a11y_non_semantic_clickable',
            severity: 'medium',
            url,
            detail: `Klavyeyle erişilemeyen tıklanabilir <${div.tag}> tespit edildi: "${div.text}".`,
            screenshot: screenshotDesktop,
          });
        }
      }

      // Check network failures
      for (const fr of failedRequests) {
        findings.push({
          kind: 'network_error',
          severity: 'high',
          url,
          detail: `Başarısız ağ isteği: HTTP ${fr.status} (${fr.url}).`,
          screenshot: screenshotDesktop,
        });
      }

      // Check if page has an empty text input; avoid false "dead button" alarm when submit expects input.
      const hasEmptyTextInput = await page.evaluate(() =>
        Array.from(document.querySelectorAll('input[type="text"], input:not([type]), textarea'))
          .some((el) => !(el.value || '').trim())
      );

      // Click buttons safely (zero-LLM state exploration)
      const clickedButtons = [];
      for (const btn of domInfo.buttons) {
        if (btn.disabled) continue;
        controlsExercised += 1;
        const label = btn.text || btn.ariaLabel || `button#${btn.idx}`;
        const beforeText = await page.evaluate(() => document.body.innerText);
        const beforeStorage = await page.evaluate(() => JSON.stringify(localStorage));
        const beforeUrl = page.url();
        const beforeErrCount = pageErrors.length;
        let clickFailed = false;
        let clickError = '';

        try {
          await page.locator('button').nth(btn.idx).click({ timeout: 1500 });
          await page.waitForTimeout(120);
        } catch (err) {
          clickFailed = true;
          clickError = (err.message || String(err)).split('\n')[0];
        }

        const afterText = await page.evaluate(() => document.body.innerText);
        const afterStorage = await page.evaluate(() => JSON.stringify(localStorage));
        const afterUrl = page.url();
        const afterHash = sha16(afterUrl + '|' + afterText);
        const raisedError = pageErrors.length > beforeErrCount;

        stateGraphEdges.push({
          from_state: stateHash,
          action: `click:${label}`,
          to_state: afterHash,
          dom_changed: beforeText !== afterText,
          storage_changed: beforeStorage !== afterStorage,
          url_changed: beforeUrl !== afterUrl,
          click_failed: clickFailed,
        });
        replayTrace.push({ action: 'click', label, url, ok: !clickFailed });

        clickedButtons.push({ label, clickFailed, raisedError });

        if (clickFailed) {
          findings.push({
            kind: 'obscured_or_unclickable_button',
            severity: 'high',
            url,
            detail: `Buton tıklanamadı veya üstü kapalı ("${label}"): ${clickError}`,
            screenshot: screenshotDesktop,
          });
        } else if (
          !raisedError &&
          !hasEmptyTextInput &&
          beforeText === afterText &&
          beforeStorage === afterStorage &&
          beforeUrl === afterUrl
        ) {
          findings.push({
            kind: 'dead_or_noop_button',
            severity: 'high',
            url,
            detail: `Butona tıklandı ancak DOM, localStorage veya URL değişmedi ("${label}").`,
            screenshot: screenshotDesktop,
          });
        }
      }

      // Metamorphic reload-persistence probe (zero-LLM). Judge observable data effects,
      // not translated success copy: DOM and browser storage before and after reload.
      if (hasEmptyTextInput && domInfo.buttons.length > 0 && pageErrors.length === 0) {
        // Earlier generic button exploration may have changed the page. Start the probe
        // from a fresh state so its before/after observations belong to this action.
        let probeResetSucceeded = true;
        await page.reload({ waitUntil: 'networkidle', timeout: 10000 }).catch(() => { probeResetSucceeded = false; });
        const marker = `eminqa_probe_${slug}`;
        const probeBaseline = await page.evaluate(() => ({
          outcomeRegions: Array.from(document.querySelectorAll('[role="status"], [role="alert"], [aria-live], output'))
            .map((el) => (el.innerText || el.textContent || '').trim()),
        }));
        const filled = probeResetSucceeded && await page.evaluate((m) => {
          const el = document.querySelector('input[type="text"], input:not([type]), textarea');
          if (!el) return false;
          el.value = m;
          el.dispatchEvent(new Event('input', { bubbles: true }));
          el.dispatchEvent(new Event('change', { bubbles: true }));
          return true;
        }, marker);
        if (filled) {
          replayTrace.push({ action: 'probe_fill', url, marker });
          const beforeStorage = await page.evaluate(() => ({ local: JSON.stringify(localStorage), session: JSON.stringify(sessionStorage) }));
          let clickSucceeded = true;
          await page.locator('button').first().click({ timeout: 1500 }).catch(() => { clickSucceeded = false; });
          await page.waitForTimeout(150);
          const afterAction = await page.evaluate((m) => ({
            dom: document.body.innerText?.includes(m) ?? false,
            fieldCleared: !Array.from(document.querySelectorAll('input[type="text"], input:not([type]), textarea')).some((el) => el.value === m),
            outcomeRegions: Array.from(document.querySelectorAll('[role="status"], [role="alert"], [aria-live], output'))
              .map((el) => (el.innerText || el.textContent || '').trim()),
            local: JSON.stringify(localStorage), session: JSON.stringify(sessionStorage),
          }), marker);
          const nonEmptyOutcome = afterAction.outcomeRegions.some((value) => value.length > 0);
          const outcomeRegionChanged = JSON.stringify(afterAction.outcomeRegions) !== JSON.stringify(probeBaseline.outcomeRegions);
          const storageChanged = afterAction.local !== beforeStorage.local || afterAction.session !== beforeStorage.session;
          const markerInStorageAfterAction = afterAction.local.includes(marker) || afterAction.session.includes(marker);
          const structuralSubmissionSignal = afterAction.fieldCleared && nonEmptyOutcome && outcomeRegionChanged;
          const observableAcceptance = afterAction.dom || markerInStorageAfterAction;
          let reloadSucceeded = true;
          await page.reload({ waitUntil: 'networkidle', timeout: 10000 }).catch(() => { reloadSucceeded = false; });
          await page.waitForTimeout(150);
          const afterReload = await page.evaluate((m) => ({
            dom: document.body.innerText?.includes(m) ?? false,
            input: Array.from(document.querySelectorAll('input,textarea')).some((el) => el.value === m),
            local: JSON.stringify(localStorage), session: JSON.stringify(sessionStorage),
          }), marker);
          const persisted = reloadSucceeded && (afterReload.dom || afterReload.local.includes(marker) || afterReload.session.includes(marker));
          const status = !reloadSucceeded ? 'INCONCLUSIVE' : persisted ? 'PASS' : observableAcceptance ? 'FAIL' : 'INCONCLUSIVE';
          persistenceProbes.push({ url, status, marker, clickSucceeded, reloadSucceeded, evidence: { markerObservedAfterAction: afterAction.dom, markerInStorageAfterAction, storageChanged, inputCleared: afterAction.fieldCleared, outcomeRegionChanged, nonEmptyOutcomeRegion: nonEmptyOutcome, structuralSubmissionSignal, markerObservedAfterReload: afterReload.dom, markerInInputAfterReload: afterReload.input, markerInLocalStorage: afterReload.local.includes(marker), markerInSessionStorage: afterReload.session.includes(marker) } });
          replayTrace.push({ action: 'probe_reload_check', url, status, clickSucceeded, reloadSucceeded, storageChanged, persisted });
          if (status === 'FAIL') {
            findings.push({ kind: 'fake_save_not_persisted', severity: 'high', url,
              detail: `İşlemden sonra veri DOM veya depolamada gözlendi, ancak yenileme sonrasında hiçbir kontrol edilen kalıcılık yüzeyinde bulunamadı ("${marker}").`,
              screenshot: screenshotDesktop });
          }
        } else {
          persistenceProbes.push({
            url,
            status: 'INCONCLUSIVE',
            marker,
            clickSucceeded: false,
            reloadSucceeded: probeResetSucceeded,
            evidence: { probeStarted: false, reason: probeResetSucceeded ? 'text input unavailable after reset' : 'page reset failed' },
          });
        }
      }

      // Record uncaught JS errors
      for (const err of pageErrors) {
        findings.push({
          kind: 'js_pageerror',
          severity: 'high',
          url,
          detail: `Yakalanmamış JavaScript hatası: ${err}`,
          screenshot: screenshotDesktop,
        });
      }

      // Check mobile viewport overflow (390x844)
      await page.setViewportSize({ width: 390, height: 844 });
      await page.waitForTimeout(100);
      const overflow = await page.evaluate(() => ({
        scrollWidth: document.documentElement.scrollWidth,
        clientWidth: document.documentElement.clientWidth,
      }));
      if (overflow.scrollWidth > overflow.clientWidth + 1) {
        const screenshotMobile = `screenshots/${slug}.mobile.png`;
        await page.screenshot({ path: path.join(outDir, screenshotMobile), fullPage: true });
        findings.push({
          kind: 'mobile_overflow',
          severity: 'medium',
          url,
          detail: `Mobil görünümde yatay taşma: scrollWidth=${overflow.scrollWidth}px > clientWidth=${overflow.clientWidth}px.`,
          screenshot: screenshotMobile,
        });
      }

      pages.push({
        url,
        stateHash,
        isNewState,
        buttonsFound: domInfo.buttons.length,
        clickedButtons,
        consoleErrors,
        pageErrors,
        failedRequests,
        screenshotDesktop,
      });

      page.off('console', onConsole);
      page.off('pageerror', onPageError);
      page.off('response', onResponse);
    }
  } finally {
    await browser.close();
  }

  const report = {
    schema_version: '1.0.0',
    mode: 'explore',
    start_url: startUrl,
    started_at: startedAt,
    finished_at: new Date().toISOString(),
    duration_ms: Date.now() - t0,
    model_used: 'none (deterministic DOM/accessibility exploration)',
    human_simulation_note:
      'Bu motor deterministik DOM/erişilebilirlik keşfi yapar; gerçek insan davranışının eksiksiz simülasyonu değildir.',
    visited_pages: pages.length,
    unique_states: visitedStates.size,
    coverage: {
      states_discovered: stateGraphNodes.length,
      edges_explored: stateGraphEdges.length,
      controls_total: controlsTotal,
      controls_exercised: controlsExercised,
      control_coverage_ratio: controlsTotal === 0 ? 1 : Number((controlsExercised / controlsTotal).toFixed(3)),
    },
    state_graph: {
      nodes: stateGraphNodes,
      edges: stateGraphEdges,
    },
    replay_trace: replayTrace,
    findings_count: findings.length,
    findings,
    persistence_probes: persistenceProbes,
    pages,
  };

  fs.writeFileSync(path.join(outDir, 'web-report.json'), JSON.stringify(report, null, 2));
  console.log(JSON.stringify({
    ok: true,
    visited_pages: pages.length,
    unique_states: visitedStates.size,
    findings_count: findings.length,
    duration_ms: report.duration_ms,
    report: path.join(outDir, 'web-report.json'),
  }));
}

async function runScenario(opts) {
  const scenarioFile = opts.file;
  const outDir = opts.out || 'web-evidence';
  const baseUrlOverride = opts['base-url'];
  if (!scenarioFile) throw new Error('--file zorunludur');

  const scenario = JSON.parse(fs.readFileSync(scenarioFile, 'utf8'));
  const baseUrl = baseUrlOverride || scenario.base_url;
  const baseOrigin = new URL(baseUrl).origin;
  ensureDir(path.join(outDir, 'screenshots'));

  const browser = await launchBrowser();
  const allowExternal = Boolean(opts['allow-external-network']);
  const context = await browser.newContext({
    viewport: { width: 1280, height: 800 },
    acceptDownloads: false,
    serviceWorkers: 'block',
  });
  await isolateContext(context, baseOrigin, allowExternal);
  const page = await context.newPage();

  const startedAt = new Date().toISOString();
  const t0 = Date.now();
  const results = [];

  try {
    for (const tc of scenario.cases) {
      const cStart = Date.now();
      const failures = [];
      const pageErrors = [];
      const failedRequests = [];

      const onPageError = (err) => pageErrors.push(err.message || String(err));
      const onResponse = (res) => {
        if (res.status() >= 400) failedRequests.push(`${res.status()} ${res.url()}`);
      };
      page.on('pageerror', onPageError);
      page.on('response', onResponse);

      try {
        for (const step of tc.steps) {
          if (step.action === 'goto') {
            await page.goto(new URL(step.url, baseUrl).href, { waitUntil: 'networkidle', timeout: 10000 });
          } else if (step.action === 'fill') {
            await page.locator(step.selector).fill(step.value, { timeout: 3000 });
          } else if (step.action === 'click') {
            await page.locator(step.selector).click({ timeout: 3000 });
          } else if (step.action === 'press') {
            await page.keyboard.press(step.key);
          } else if (step.action === 'reload') {
            await page.reload({ waitUntil: 'networkidle', timeout: 10000 });
          } else if (step.action === 'viewport') {
            await page.setViewportSize({ width: step.width, height: step.height });
          } else if (step.action === 'wait') {
            await page.waitForTimeout(step.ms || 200);
          } else if (step.action === 'assert_text') {
            const actual = (await page.locator(step.selector).innerText({ timeout: 3000 })).trim();
            if (!actual.includes(step.contains)) {
              failures.push(`Beklenen metin yok (${step.selector}): beklenen="${step.contains}", gerçek="${actual}"`);
            }
          } else if (step.action === 'assert_no_overflow') {
            const ov = await page.evaluate(() => ({
              sw: document.documentElement.scrollWidth,
              cw: document.documentElement.clientWidth,
            }));
            if (ov.sw > ov.cw + 1) {
              failures.push(`Yatay taşma tespit edildi: scrollWidth=${ov.sw}px > clientWidth=${ov.cw}px`);
            }
          }
        }
        if (tc.forbid_page_errors && pageErrors.length > 0) {
          failures.push(`JS hatası: ${pageErrors.join('; ')}`);
        }
        if (tc.forbid_failed_requests && failedRequests.length > 0) {
          failures.push(`Başarısız ağ isteği: ${failedRequests.join('; ')}`);
        }
      } catch (err) {
        failures.push((err.message || String(err)).split('\n')[0]);
      }

      const shot = `screenshots/${tc.id}.png`;
      await page.screenshot({ path: path.join(outDir, shot), fullPage: true }).catch(() => {});

      results.push({
        id: tc.id,
        title: tc.title,
        status: failures.length === 0 ? 'PASS' : 'FAIL',
        duration_ms: Date.now() - cStart,
        failures,
        page_errors: pageErrors,
        failed_requests: failedRequests,
        screenshot: shot,
      });

      page.off('pageerror', onPageError);
      page.off('response', onResponse);
    }
  } finally {
    await browser.close();
  }

  const report = {
    schema_version: '1.0.0',
    mode: 'scenario',
    name: scenario.name,
    base_url: baseUrl,
    started_at: startedAt,
    finished_at: new Date().toISOString(),
    duration_ms: Date.now() - t0,
    model_used: 'none (deterministic Playwright)',
    cases: results,
  };

  fs.writeFileSync(path.join(outDir, 'web-report.json'), JSON.stringify(report, null, 2));
  const failed = results.filter((r) => r.status === 'FAIL').length;
  console.log(JSON.stringify({ ok: failed === 0, total: results.length, failed, duration_ms: report.duration_ms }));
  if (failed > 0) process.exitCode = 1;
}

const { mode, opts } = parseArgs(process.argv);
if (mode === 'explore') {
  await runExplore(opts);
} else if (mode === 'scenario') {
  await runScenario(opts);
} else {
  console.error('Kullanım: node eminqa-web.mjs <explore|scenario> ...');
  process.exit(2);
}
