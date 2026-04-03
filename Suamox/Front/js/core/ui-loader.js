export async function loadComponent(name) {
  console.log(`[UI] Loading component: ${name}`);
  
  const el = document.querySelector(`[data-component="${name}"]`);
  if (!el) {
    console.warn(`[UI] Component placeholder not found: ${name}`);
    return;
  }
  console.log(`[UI] Found placeholder for ${name}`);
  
  try {
    console.log(`[UI] Fetching components/${name}.html...`);
    const res = await fetch(`components/${name}.html`);
    console.log(`[UI] Fetch response status: ${res.status} ${res.statusText}`);
    console.log(`[UI] Response Content-Type: ${res.headers.get('content-type')}`);
    
    if (!res.ok) {
      console.error(`[UI] Failed to load ${name}.html: ${res.status}`);
      return;
    }
    
    const html = await res.text();
    console.log(`[UI] Fetched ${html.length} bytes for ${name}`);
    console.log(`[UI] First 100 chars: ${html.substring(0, 100)}`); // Debug: preview loaded HTML
    
    el.innerHTML = html;
    console.log(`[UI] Injected ${name} into DOM`);
  } catch (err) {
    console.error(`[UI] Error loading ${name}.html:`, err);
    console.error(`[UI] Error stack:`, err.stack);
  }
}

export async function loadUI() {
  console.log("[UI] Starting component loading...");
  
  // Load sequentially for easier debugging
  await loadComponent("topbar");
  await loadComponent("files");
  await loadComponent("editor");
  await loadComponent("canvas");
  await loadComponent("testbench");
  await loadComponent("fdtd-control");
  
  console.log("[UI] All components loaded");
}
