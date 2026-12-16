const status = document.querySelector("#status");
const collection = document.querySelector("#collection");
const save = document.querySelector("#save");

function show(text, failed) {
  status.textContent = text;
  status.className = failed ? "error" : "";
}

const blocked = /^(chrome|chrome-extension|edge|about|devtools|view-source):/i;

async function host(message) {
  return chrome.runtime.sendNativeMessage("app.openyourdesign.host", message);
}

async function loadCollections() {
  try {
    const response = await host({ version: 1, op: "collections" });
    if (!response?.ok) {
      show(response?.error || "The capture host did not answer.", true);
      return;
    }
    if (response.library) {
      show(`Saving into ${response.library_kind || "this library"}: ${response.library}`, false);
    }
    for (const item of response.collections || []) {
      const option = document.createElement("option");
      option.value = item.id;
      option.textContent = item.name;
      collection.append(option);
    }
  } catch (error) {
    save.disabled = true;
    show("The capture host is not installed. Review the host manifest, then install it before saving.", true);
  }
}

function measurements() {
  const nodes = Array.from(document.querySelectorAll("body, header, main, h1, h2, p, a, button"))
    .filter((node) => {
      const rect = node.getBoundingClientRect();
      return rect.width > 0 && rect.height > 0;
    })
    .slice(0, 16);
  return nodes.map((node) => {
    const style = getComputedStyle(node);
    return {
      element: node.tagName.toLowerCase(),
      color: style.color,
      backgroundColor: style.backgroundColor,
      fontFamily: style.fontFamily,
      fontSize: style.fontSize,
      fontWeight: style.fontWeight,
      lineHeight: style.lineHeight,
      padding: style.padding,
      margin: style.margin,
      gap: style.gap,
      borderRadius: style.borderRadius,
    };
  });
}

save.addEventListener("click", async () => {
  save.disabled = true;
  show("Saving…", false);
  try {
    const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
    if (!tab?.id || !tab.url || blocked.test(tab.url)) {
      show("This browser page cannot be saved.", true);
      save.disabled = false;
      return;
    }
    const image = await chrome.tabs.captureVisibleTab({ format: "png" });
    let measured = [];
    if (document.querySelector("#measure").checked) {
      const [result] = await chrome.scripting.executeScript({
        target: { tabId: tab.id },
        func: measurements,
      });
      measured = result?.result || [];
    }
    const response = await host({
      version: 1,
      op: "capture",
      url: tab.url,
      title: tab.title || "Browser capture",
      viewport: { width: tab.width || 0, height: tab.height || 0 },
      captured_at: new Date().toISOString(),
      collection: collection.value,
      png_base64: image.replace(/^data:image\/png;base64,/, ""),
      measurements: measured,
    });
    if (!response?.ok) throw new Error(response?.error || "Save failed");
    const where = response.library ? ` Saved in ${response.library}.` : "";
    if (response.duplicate) {
      show(`“${response.title}” is already in the Inbox.${where}`, false);
    } else {
      show(`Saved “${response.title}”. It is in the Inbox.${where}`, false);
    }
    if (document.querySelector("#prepare").checked && response.id && !response.duplicate) {
      const prepared = await host({ version: 1, op: "prepare", id: response.id });
      if (!prepared?.ok) throw new Error(prepared?.error || "Analysis was not prepared");
      show(`Saved “${response.title}”. Analysis is ready and still needs approval in the app.${where}`, false);
    }
  } catch (error) {
    show(String(error.message || error), true);
    save.disabled = false;
  }
});

loadCollections();
