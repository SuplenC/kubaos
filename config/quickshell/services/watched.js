.pragma library

// Whose weather the clock card shows, "home" or a clock's zone (`whose`), whose official warnings
// are read: none while the panel open (`current`) isn't the clock or the clock shows no city's
// weather (`view`), or while `known` finds no city with a forecast for `whose`.
function watched(current, view, whose, known) {
    if (current !== "clock" || view !== "weather")
        return "";
    return known(whose) ? whose : "";
}
