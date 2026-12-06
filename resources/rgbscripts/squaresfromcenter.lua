-- ==========================================================
-- Squares From Center (QLC+ David Garyga) — porte Lua com fase contínua
-- Quadrados concêntricos crescendo do centro da matriz.
-- ==========================================================
apiVersion = 2
name = "Squares From Center"
author = "David Garyga"

properties = {
    { name = "fillSquares", display = "Preencher quadrados", type = "list",
      values = "No,Yes", default = "No" }
}

function rgbMapStepCount(width, height)
    local maximum = math.max(width, height)
    return math.floor((maximum + 1) / 2)
end

function rgbMap(width, height, rgb, step)
    local count = math.floor((math.max(width, height) + 1) / 2)
    local frame = math.floor(step * count)
    if frame >= count then frame = count - 1 end
    if frame < 0 then frame = 0 end

    local center_x = math.floor((width + 1) / 2) - 1
    local center_y = math.floor((height + 1) / 2) - 1
    local extra_x = (width % 2 == 0) and 1 or 0
    local extra_y = (height % 2 == 0) and 1 or 0
    local fill = (fillSquares == "Yes")

    local map = {}
    for y = 1, height do
        map[y] = {}
        local y0 = y - 1
        local inside_y = y0 >= (center_y - frame) and y0 <= (center_y + frame + extra_y)
        local edge_y = y0 == (center_y - frame) or y0 == (center_y + frame + extra_y)
        for x = 1, width do
            local x0 = x - 1
            local inside_x = x0 >= (center_x - frame) and x0 <= (center_x + frame + extra_x)
            local edge_x = x0 == (center_x - frame) or x0 == (center_x + frame + extra_x)

            local lit
            if fill then
                lit = inside_x and inside_y
            else
                lit = (edge_x and inside_y) or (edge_y and inside_x)
            end
            map[y][x] = lit and rgb or 0
        end
    end
    return map
end
