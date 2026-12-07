local servers = {
    { name = "haze", command = "haze", args = {"lsp"} },
}

local function start_for_buffer(event)
    if event.language ~= "haze" then
        return
    end

    for _, server in ipairs(servers) do
        if hexal.lsp.start({
            name = server.name,
            command = server.command,
            args = server.args,
            language_id = "haze",
        }) then
            return
        end
    end
end

hexal.events.on("buffer_opened", start_for_buffer)
