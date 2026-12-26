# `kubaos-weather` (home/curated.nix): the weather service the clock card and
# the bar read their forecast from. home/weather.nix installs it.
#
# It reads Open-Meteo through curl, whose path is built in, so the shell's PATH
# can't put another program in its place.
{
  lib,
  buildCrate,
  curl,
}:

buildCrate "kubaos-weather" {
  pname = "kubaos-weather";

  KUBAOS_WEATHER_CURL = lib.getExe curl;

  meta = {
    description = "KubaOS's weather: Open-Meteo's forecast, air quality and city search for the clock card";
    license = with lib.licenses; [
      mit
      asl20
    ];
    mainProgram = "kubaos-weather";
    platforms = lib.platforms.linux;
  };
}
