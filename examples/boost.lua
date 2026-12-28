-- Aqua · Lua 5.4
function on_start()
    print("Hello from Aqua!")
end

function on_star()
    message = "Stars: " .. score .. " / " .. total
end

function on_button(id)
    if id == "boost" then
        print(id)
    end
end

function on_update(dt)
    -- speed = 6 + math.sin(time)
end
