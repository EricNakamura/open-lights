-- ==========================================================
-- One By One (QLC+ Jano Svitok) — porte Lua com fase contínua
-- Um LED por vez percorre a matriz em ordem de leitura.
-- ==========================================================
apiVersion = 2
name = "One By One"
author = "Jano Svitok"

function rgbMapStepCount(width, height)
    return width * height
end

function rgbMap(width, height, rgb, step)
    local count = width * height
    local index = math.floor(step * count)
    if index >= count then index = count - 1 end
    if index < 0 then index = 0 end

    local target_x = index % width
    local target_y = math.floor(index / width)

    local map = {}
    for y = 1, height do
        map[y] = {}
        for x = 1, width do
            map[y][x] = ((x - 1) == target_x and (y - 1) == target_y) and rgb or 0
        end
    end
    return map
end
