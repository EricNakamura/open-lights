-- ==========================================================
-- Even/Odd (QLC+ Heikki Junnila) — porte Lua com fase contínua
-- Alterna LEDs pares e ímpares (xadrez em matrizes 2D).
-- ==========================================================
apiVersion = 2
name = "Even/Odd"
author = "Heikki Junnila"

function rgbMapStepCount(width, height)
    return 2
end

function rgbMap(width, height, rgb, step)
    local phase = math.floor(step * 2) % 2

    local map = {}
    for y = 1, height do
        map[y] = {}
        for x = 1, width do
            local index = (y - 1) * width + (x - 1)
            map[y][x] = ((index + phase) % 2 == 0) and rgb or 0
        end
    end
    return map
end
