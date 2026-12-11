import re
import sys
from pathlib import Path
from playwright.sync_api import sync_playwright, TimeoutError as PlaywrightTimeoutError

OUTPUT = Path("honda-civic-ek9-turbo.zip")
SOURCES = [
    ("DLCfun mirror", "https://dlcfun.com/pt/assetto-corsa/honda-civic-ek9-turbo-mod"),
    ("ModsFire", "https://modsfire.com/69xFaDy018b73C0"),
]


def valid_zip(path):
    return path.exists() and path.stat().st_size > 1_000_000 and path.read_bytes()[:2] == b"PK"


def attempt_direct_links(page):
    # Some mirrors expose a direct archive href in their HTML. Request it
    # using the browser context so cookies and normal referrers are retained.
    for frame in page.frames:
        try:
            anchors = frame.locator("a[href]").all()
        except Exception:
            continue
        for anchor in anchors:
            try:
                href = anchor.get_attribute("href") or ""
                label = " ".join((anchor.inner_text(timeout=800) or "").split())
                if not re.search(r"\.zip(?:$|[?#])", href, re.I):
                    continue
                print("Direct archive candidate:", label, href)
                response = page.request.get(href, timeout=60000)
                if response.ok:
                    body = response.body()
                    if len(body) > 1_000_000 and body[:2] == b"PK":
                        OUTPUT.write_bytes(body)
                        return True
            except Exception as exc:
                print("Direct link check:", str(exc)[:300])
    return False


def click_download_controls(page):
    for frame in page.frames:
        try:
            elements = frame.locator("a, button, input[type=button], input[type=submit]").all()
        except Exception:
            continue
        for element in elements:
            try:
                if not element.is_visible():
                    continue
                label = " ".join(
                    (element.inner_text(timeout=800) or element.get_attribute("value") or "").split()
                )
                if not re.search(r"download|baixar mod|gerar link", label, re.I):
                    continue
                print("Trying page control:", repr(label))
                try:
                    with page.expect_download(timeout=12000) as event:
                        element.click(timeout=5000)
                    download = event.value
                    download.save_as(str(OUTPUT.resolve()))
                    if valid_zip(OUTPUT):
                        return True
                except PlaywrightTimeoutError:
                    # If the page redirected to another step, inspect it next.
                    page.wait_for_timeout(1500)
                    if attempt_direct_links(page):
                        return True
            except Exception as exc:
                print("Control error:", str(exc)[:300])
    return False


def main():
    with sync_playwright() as p:
        browser = p.chromium.launch(headless=True)
        context = browser.new_context(accept_downloads=True)
        for label, url in SOURCES:
            page = context.new_page()
            try:
                print("Opening source:", label, url)
                page.goto(url, wait_until="domcontentloaded", timeout=60000)
                page.wait_for_timeout(1800)
                print("Page state:", page.url, "|", page.title())
                if "just a moment" in page.title().lower():
                    print("Source shows a bot-protection page; not attempting to bypass it.")
                    continue
                if attempt_direct_links(page):
                    print("Saved direct ZIP:", OUTPUT.resolve(), OUTPUT.stat().st_size)
                    browser.close()
                    return
                if click_download_controls(page):
                    print("Saved browser ZIP:", OUTPUT.resolve(), OUTPUT.stat().st_size)
                    browser.close()
                    return
                print("No working archive control found on", label)
            except Exception as exc:
                print("Source attempt failed:", label, repr(exc))
        browser.close()
    if not valid_zip(OUTPUT):
        raise RuntimeError("No accessible direct ZIP was provided by the public mirrors.")
    print("Downloaded:", OUTPUT.resolve(), OUTPUT.stat().st_size)


if __name__ == "__main__":
    try:
        main()
    except Exception as exc:
        print(f"HONDA_DOWNLOAD_ERROR: {exc}", file=sys.stderr)
        raise
