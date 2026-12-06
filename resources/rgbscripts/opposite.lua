-- ==========================================================
-- Opposite (QLC+ Massimo Callegari) — porte Lua com fase contínua
-- Linhas (ou colunas) alternadas andam em sentidos opostos.
-- ==========================================================
apiVersion = 2
name = "Opposite"
author = "Massimo Callegari"

properties = {
    { name = "orientation", display = "Orientação", type = "list",
      values = "Horizontal,Vertical", default = "Horizontal" }
}

function rgbMapStepCount(width, height)
    if orientation == "Vertical" then
        return height
    end
    return width
end

function rgbMap(width, height, rgb, step)
    local horizontal = (orientation ~= "Vertical")
    local span = horizontal and width or height
    local position = math.floor(step * span)
    if position >= span then position = span - 1 end
    if position < 0 then position = 0 end

    local map = {}
    for y = 1, height do
        map[y] = {}
        for x = 1, width do
            local pos, lane
            if horizontal then
                pos, lane = x - 1, (y - 1) % 2
            else
                pos, lane = y - 1, (x - 1) % 2
            end
            local target = (lane == 0) and position or (span - 1 - position)
            map[y][x] = (pos == target) and rgb or 0
        end
    end
    return map
end
