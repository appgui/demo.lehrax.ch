// Starts the app. ./pkg/ is served from target/web_pkg/client, which `just build native ui_client_web` fills.
import init from "./pkg/ui_client.js";

init();
