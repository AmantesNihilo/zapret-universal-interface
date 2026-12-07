-- Apply ZUI's optional overrides after the upstream blobs.lua initializer.
local function load_override(variable, blob)
    local name = os.getenv(variable)
    if not name or name == "" then return end
    local file = assert(io.open("bin/" .. name, "rb"))
    local data = file:read("*a")
    file:close()
    assert(data and #data > 0, "Empty Flowseal override: " .. name)
    _G[blob] = data
end

load_override("ZUI_FLOWSEAL_DISCORD_FAKE", "ACTIVE_DISCORD")
load_override("ZUI_FLOWSEAL_GAME_FAKE", "ACTIVE_GAME")
