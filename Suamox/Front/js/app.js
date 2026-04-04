// app.js - Application entry point
import { log, error } from "./core/logger.js";
import { boot } from "./core/boot.js";

log("[APP] Starting");

boot().catch(err => {
  error("[APP] Boot failed:", err);
});
