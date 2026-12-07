-- ==========================================================
-- Fill From Center (QLC+ Massimo Callegari) — porte Lua com fase contínua
-- Preenche do centro para as bordas (ou vice-versa no ciclo).
-- ==========================================================
apiVersion = 2
name = "Fill From Center"
author = "Massimo Callegari"

properties = {
    { name = "orientation", display = "Orientação", type = "list",
      values = "Horizontal,Vertical", default = "Horizontal" }
}

local function span_for(width, height)
    if orientation == "Vertical" then
        return height
    end
    return width
end

function rgbMapStepCount(width, height)
    return math.floor((span_for(width, height) + 1) / 2)
end

function rgbMap(width, height, rgb, step)
    local span = span_for(width, height)
    local count = math.floor((span + 1) / 2)
    local frame = math.floor(step * count)
    if frame >= count then frame = count - 1 end
    if frame < 0 then frame = 0 end

    local center = count - 1
    local extra = (span % 2 == 0) and 1 or 0
    local low = center - frame
    local high = center + frame + extra
    local horizontal = (orientation ~= "Vertical")

    local map = {}
    for y = 1, height do
        map[y] = {}
        for x = 1, width do
            local position = horizontal and (x - 1) or (y - 1)
            map[y][x] = (position >= low and position <= high) and rgb or 0
        end
    end
    return map
end
