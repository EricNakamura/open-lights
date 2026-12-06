-- ==========================================================
-- Fill (QLC+ Massimo Callegari) — porte Lua com fase contínua
-- Preenche a matriz da borda para o lado escolhido.
-- ==========================================================
apiVersion = 2
name = "Fill"
author = "Massimo Callegari"

properties = {
    { name = "orientation", display = "Orientação", type = "list",
      values = "Horizontal,Vertical,Horizontal Reversed,Vertical Reversed",
      default = "Horizontal" }
}

function rgbMapStepCount(width, height)
    if orientation == "Horizontal" or orientation == "Horizontal Reversed" then
        return width
    end
    return height
end

function rgbMap(width, height, rgb, step)
    local horizontal = (orientation == "Horizontal" or orientation == "Horizontal Reversed")
    local reversed = (orientation == "Horizontal Reversed" or orientation == "Vertical Reversed")
    local span = horizontal and width or height
    local progress = math.floor(step * span)
    if progress >= span then progress = span - 1 end
    if progress < 0 then progress = 0 end

    local map = {}
    for y = 1, height do
        map[y] = {}
        for x = 1, width do
            local pos = (horizontal and (x - 1) or (y - 1))
            local lit
            if reversed then
                lit = pos >= (span - 1 - progress)
            else
                lit = pos <= progress
            end
            map[y][x] = lit and rgb or 0
        end
    end
    return map
end
