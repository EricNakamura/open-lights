-- ==========================================================
-- Waves (QLC+ Nathan Durnan) — porte Lua com fase contínua
-- Onda com cauda percorrendo a matriz (ou entrando/saindo).
-- ==========================================================
apiVersion = 2
name = "Waves"
author = "Nathan Durnan"

properties = {
    { name = "taillength", display = "Tamanho da cauda %", type = "range",
      min = 0, max = 100, default = 50 },
    { name = "tailfade", display = "Cauda com fade", type = "list",
      values = "No,Yes", default = "Yes" },
    { name = "direction", display = "Direção", type = "list",
      values = "Right,Left,In,Out", default = "Right" },
    { name = "orientation", display = "Orientação", type = "list",
      values = "Horizontal,Vertical", default = "Horizontal" }
}

local function span_for(width, height)
    if orientation == "Vertical" then
        return height
    end
    return width
end

local function tail_for(span)
    local tail = math.floor(span * taillength / 100 + 0.5)
    if tail < 1 then tail = 1 end
    return tail
end

local function fade(rgb, factor)
    if factor < 0 then factor = 0 end
    if factor > 1 then factor = 1 end
    local r = math.floor(rgb / 65536) % 256
    local g = math.floor(rgb / 256) % 256
    local b = rgb % 256
    return math.floor(r * factor + 0.5) * 65536
        + math.floor(g * factor + 0.5) * 256
        + math.floor(b * factor + 0.5)
end

function rgbMapStepCount(width, height)
    local span = span_for(width, height)
    return span + tail_for(span)
end

function rgbMap(width, height, rgb, step)
    local span = span_for(width, height)
    local tail = tail_for(span)
    local cycle = span + tail
    local head = step * cycle
    local center = math.floor((span + 1) / 2) - 1
    local horizontal = (orientation ~= "Vertical")
    local with_fade = (tailfade == "Yes")

    local map = {}
    for y = 1, height do
        map[y] = {}
        for x = 1, width do
            local pos = horizontal and (x - 1) or (y - 1)
            local distance
            if direction == "Left" then
                distance = span - 1 - pos
            elseif direction == "In" then
                distance = math.min(pos, span - 1 - pos)
            elseif direction == "Out" then
                distance = math.abs(pos - center)
            else
                distance = pos
            end

            local lit = distance <= head and distance > (head - tail)
            if not lit then
                map[y][x] = 0
            elseif with_fade then
                map[y][x] = fade(rgb, 1 - (head - distance) / tail)
            else
                map[y][x] = rgb
            end
        end
    end
    return map
end
