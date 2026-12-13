local servers = {
    { name = "ocelot-lsp", command = "ocelot", args = {"lsp"} },
}

local function start_for_buffer(event)
    if event.language ~= "ocelot" then
        return
    end

    for _, server in ipairs(servers) do
        if hexal.lsp.start({
            name = server.name,
            command = server.command,
            args = server.args,
            language_id = "ocelot",
        }) then
            return
        end
    end
end

hexal.events.on("buffer_opened", start_for_buffer)
