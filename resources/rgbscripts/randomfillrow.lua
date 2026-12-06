-- ==========================================================
-- Random Fill Row (QLC+ David Garyga) — porte Lua com fase contínua
-- Acumula linhas em ordem pseudoaleatória até preencher tudo.
-- ==========================================================
apiVersion = 2
name = "Random Fill Row"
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
    return height
end

function rgbMap(width, height, rgb, step)
    local count = height
    local frame = math.floor(step * count)
    if frame >= count then frame = count - 1 end
    if frame < 0 then frame = 0 end

    local order = shuffled(count)
    local lit = {}
    for index = 1, frame + 1 do
        lit[order[index] - 1] = true
    end

    local map = {}
    for y = 1, height do
        map[y] = {}
        local on = lit[y - 1] or false
        for x = 1, width do
            map[y][x] = on and rgb or 0
        end
    end
    return map
end
