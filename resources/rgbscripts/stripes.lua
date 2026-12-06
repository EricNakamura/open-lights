-- ==========================================================
-- Stripes (QLC+ Massimo Callegari) — porte Lua com fase contínua
-- Uma faixa cheia varre a matriz na orientação escolhida.
-- ==========================================================
apiVersion = 2
name = "Stripes"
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
            local pos = horizontal and (x - 1) or (y - 1)
            map[y][x] = (pos == position) and rgb or 0
        end
    end
    return map
end
