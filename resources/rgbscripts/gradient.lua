-- ==========================================================
-- Gradient (QLC+ Massimo Callegari) — porte Lua com fase contínua
-- Gradiente fixo rolando na horizontal/vertical ou radial.
-- ==========================================================
apiVersion = 2
name = "Gradient"
author = "Massimo Callegari"

properties = {
    { name = "presetIndex", display = "Preset", type = "list",
      values = "Rainbow,Sunset,Abstract,Ocean", default = "Rainbow" },
    { name = "presetSize", display = "Tamanho", type = "range",
      min = 1, max = 40, default = 5 },
    { name = "orientation", display = "Orientação", type = "list",
      values = "Horizontal,Vertical,Radial", default = "Horizontal" }
}

local PRESETS = {
    { 0xFF0000, 0x00FF00, 0x0000FF },
    { 0xFFFF00, 0xFF0000 },
    { 0x5571FF, 0x00FFFF, 0xFF00FF, 0xFFFF00 },
    { 0x003AB9, 0x02EAFF }
}

local function channels(color)
    return math.floor(color / 65536) % 256,
        math.floor(color / 256) % 256,
        color % 256
end

local function pack(r, g, b)
    return (r % 256) * 65536 + (g % 256) * 256 + (b % 256)
end

local function build_gradient()
    local preset = PRESETS[1]
    if presetIndex == "Sunset" then
        preset = PRESETS[2]
    elseif presetIndex == "Abstract" then
        preset = PRESETS[3]
    elseif presetIndex == "Ocean" then
        preset = PRESETS[4]
    end
    local size = math.floor(presetSize)
    if size < 1 then size = 1 end

    local data = {}
    for index = 1, #preset do
        local start = preset[index]
        local finish = preset[index + 1] or preset[1]
        data[#data + 1] = start
        local sr, sg, sb = channels(start)
        local er, eg, eb = channels(finish)
        for offset = 1, size - 1 do
            local factor = offset / size
            data[#data + 1] = pack(
                math.floor(sr + (er - sr) * factor + 0.5),
                math.floor(sg + (eg - sg) * factor + 0.5),
                math.floor(sb + (eb - sb) * factor + 0.5)
            )
        end
    end
    return data
end

function rgbMapStepCount(width, height)
    return #build_gradient()
end

function rgbMap(width, height, rgb, step)
    local data = build_gradient()
    local length = #data
    local offset = math.floor(step * length)
    local horizontal = (orientation ~= "Vertical" and orientation ~= "Radial")
    local radial = (orientation == "Radial")
    local center_x = (width - 1) / 2
    local center_y = (height - 1) / 2

    local map = {}
    for y = 1, height do
        map[y] = {}
        for x = 1, width do
            local position
            if horizontal then
                position = x - 1
            elseif radial then
                local dx = (x - 1) - center_x
                local dy = (y - 1) - center_y
                position = math.floor(math.sqrt(dx * dx + dy * dy) + 0.5)
            else
                position = y - 1
            end
            local index = (offset + position) % length + 1
            map[y][x] = data[index]
        end
    end
    return map
end
