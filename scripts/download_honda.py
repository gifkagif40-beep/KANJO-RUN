import re
import sys
import time
from pathlib import Path
from playwright.sync_api import sync_playwright, TimeoutError as PlaywrightTimeoutError

SOURCE = "https://modsfire.com/69xFaDy018b73C0"
OUTPUT = Path("honda-civic-ek9-turbo.zip")


def visible_download_controls(page):
    found = []
    for element in page.locator("a, button").all():
        try:
            label = " ".join((element.inner_text(timeout=1000) or "").split())
            href = element.get_attribute("href") or ""
            download = element.get_attribute("download") or ""
            if re.search(r"download|generate", label + " " + href + " " + download, re.I):
                found.append((element, label, href, download))
        except Exception:
            continue
    return found


def main():
    with sync_playwright() as p:
        browser = p.chromium.launch(headless=True)
        context = browser.new_context(accept_downloads=True)
        page = context.new_page()
        page.set_default_timeout(20000)
        page.goto(SOURCE, wait_until="domcontentloaded", timeout=60000)
        page.wait_for_timeout(2500)
        print("Initial page:", page.url, "|", page.title())

        generate = page.get_by_role("link", name=re.compile(r"Generate Link", re.I)).first
        if generate.count() == 0:
            generate = page.get_by_text(re.compile(r"^Generate Link$", re.I)).first
        if generate.count() == 0:
            raise RuntimeError("The HSRC file host did not expose its Generate Link control.")

        generate.click()
        page.wait_for_load_state("domcontentloaded", timeout=30000)
        page.wait_for_timeout(2500)
        print("Download page:", page.url, "|", page.title())

        controls = visible_download_controls(page)
        for _, label, href, download in controls:
            print("Download control:", repr(label), "href=", href, "download=", download)

        # ModsFire may enable its download button after the ad/interstitial
        # scripts have initialized. Wait for a real browser download event.
        deadline = time.monotonic() + 90
        last_error = None
        while time.monotonic() < deadline:
            controls = visible_download_controls(page)
            candidates = [
                (element, label, href)
                for element, label, href, _ in controls
                if re.fullmatch(r"download(?:\s+file)?", label.strip(), re.I)
                or ("download" in href.lower() and "premium" not in href.lower())
            ]
            if not candidates:
                page.wait_for_timeout(2000)
                continue
            for element, label, href in candidates:
                try:
                    with page.expect_download(timeout=12000) as event:
                        element.click()
                    download = event.value
                    download.save_as(str(OUTPUT.resolve()))
                    print("Downloaded:", OUTPUT.resolve(), "bytes:", OUTPUT.stat().st_size)
                    browser.close()
                    if OUTPUT.stat().st_size < 1_000_000:
                        raise RuntimeError("The downloaded file is unexpectedly small.")
                    return
                except PlaywrightTimeoutError as exc:
                    last_error = exc
                    page.wait_for_timeout(1500)
                    # If the control is a direct URL, try it inside the same
                    # browser context so any generated cookies are retained.
                    if href.startswith("http"):
                        response = page.request.get(href, timeout=60000)
                        if response.ok:
                            body = response.body()
                            if body[:2] == b"PK" and len(body) > 1_000_000:
                                OUTPUT.write_bytes(body)
                                print("Downloaded by browser request:", len(body), "bytes")
                                browser.close()
                                return
            page.wait_for_timeout(2000)

        print("Final page:", page.url, "|", page.title())
        print("Remaining controls:")
        for _, label, href, download in visible_download_controls(page):
            print(repr(label), href, download)
        browser.close()
        raise RuntimeError("ModsFire did not start a ZIP download after its normal Generate Link / Download flow.") from last_error


if __name__ == "__main__":
    try:
        main()
    except Exception as exc:
        print(f"HONDA_DOWNLOAD_ERROR: {exc}", file=sys.stderr)
        raise
