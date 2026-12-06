-- ==========================================================
-- Random Column (QLC+ David Garyga) — porte Lua com fase contínua
-- Acende uma coluna por vez em ordem pseudoaleatória e estável
-- (a mesma permutação no preview e no run, sem estado).
-- ==========================================================
apiVersion = 2
name = "Random Column"
author = "David Garyga"

local function shuffled(count)
    local order = {}
    for index = 1, count do
        order[index] = index
    end
    math.randomseed(1234)
    for index = count, 2, -1 do
        local target = math.random(index)
        order[index], order[target] = order[target], order[index]
    end
    return order
end

function rgbMapStepCount(width, height)
    return width
end

function rgbMap(width, height, rgb, step)
    local count = width
    local frame = math.floor(step * count)
    if frame >= count then frame = count - 1 end
    if frame < 0 then frame = 0 end
    local target = shuffled(count)[frame + 1] - 1

    local map = {}
    for y = 1, height do
        map[y] = {}
        for x = 1, width do
            map[y][x] = ((x - 1) == target) and rgb or 0
        end
    end
    return map
end
