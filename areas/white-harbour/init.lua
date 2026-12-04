-- White Harbour's script: what the area's data cannot say. Talking to a
-- resident (E) opens a dialogue; the merchant pays Will once for listening,
-- remembered in the area's saved flags;
-- the spawn pad's beam carries Will to the ruins. It uses only the area API
-- (`area/*`) and game-ui screens.

local LINES = {
  merchant = "Welcome to White Harbour! First visit? Take these coins, and spend them well.",
  gardener = "The sea air is hard on the roses, but the spirits seem to like them.",
  radio = "...static... the old stations still whisper at night, if you listen.",
  scrap = "Everything washes up here eventually. Even robots like you.",
  ["spawn-pad"] = "The beam hums. Step in to travel to the ruins.",
}
local MERCHANT_COINS = 5

local paid = false
local talking_to = nil

local function send(topic, fields)
  bones.publish(topic, bones.messages.encode(topic, fields))
end

local function dialogue(text, action)
  return {
    layer = 240,
    back = "close",
    theme = {
      colors = { panel = "#0e121ee8", border = "#55bedc", text = "#ebf8ff", button = "#22344e", selected = "#2d84a0" },
      text_size = 16,
      button = { height = 40, background = "button", focused = { background = "selected" } },
    },
    root = {
      type = "column", width = "100%", height = "100%", justify = "end", align_items = "center", padding = 24,
      children = {
        { type = "column", width = 600, padding = 20, gap = 14,
          background = "panel", border_color = "border", border_width = 1,
          children = {
            { type = "label", text = text },
            { type = "button", text = action == "travel" and "Travel" or "Goodbye", action = action },
          } },
      },
    },
  }
end

local function close()
  if talking_to then
    send("game-ui/hide", { screen = "dialogue" })
    talking_to = nil
  end
end

local function talk(name)
  local text = LINES[name]
  if not text then
    return
  end
  talking_to = name
  local action = name == "spawn-pad" and "travel" or "close"
  send("game-ui/show", { screen = "dialogue", document = bones.json.encode(dialogue(text, action)) })
  if name == "merchant" and not paid then
    paid = true
    send("area/reward", { amount = MERCHANT_COINS, kind = "coins" })
    send("area/set-flag", { key = "merchant-paid", value = "true" })
  end
end

function init()
  bones.subscribe("area/interacted")
  bones.subscribe("area/flags")
  bones.subscribe("game-ui/action")
  bones.info("White Harbour: residents ready to talk")
end

function on_message(topic, sender, payload)
  if topic == "area/flags" and sender == "area" then
    local message = bones.messages.decode(topic, payload)
    if message then
      local flags = bones.json.decode(message.flags)
      paid = flags["merchant-paid"] == true
    end
  elseif topic == "area/interacted" and sender == "area" then
    local message = bones.messages.decode(topic, payload)
    if message then
      talk(message.name)
    end
  elseif topic == "game-ui/action" and sender == "game-ui" then
    local message = bones.messages.decode(topic, payload)
    if message and message.owner == bones.name and message.screen == "dialogue" then
      local travelling = message.action == "travel"
      close()
      if travelling then
        send("area/transition", { area = "ruins" })
      end
    end
  end
end

function shutdown()
  close()
end
