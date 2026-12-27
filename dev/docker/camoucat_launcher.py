import os
from camoucat.server import launch_server

try:
    port = int(os.environ.get("CAMOUCAT_PORT", "7777"))
except ValueError:
    raise ValueError(f"Invalid CAMOUCAT_PORT value: {os.environ.get('CAMOUCAT_PORT')}. Please provide a valid integer.")

def str_to_bool(val):
    return str(val).lower() in ("true", "1", "yes")

launch_server(
    headless=str_to_bool(os.environ.get("CAMOUCAT_HEADLESS", "True")),
    main_world_eval=str_to_bool(os.environ.get("CAMOUCAT_USE_MAIN_WORLD", "True")),
    port=port,
    host="0.0.0.0",
    ws_path=os.environ.get("CAMOUCAT_WS_PATH", "camoucat"),
    debug=str_to_bool(os.environ.get("CAMOUCAT_DEBUG", "False")),
)
