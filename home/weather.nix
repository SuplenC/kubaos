# The weather: kubaos-weather (crates/kubaos-weather), the service the clock
# card and the bar read their forecast from (the shell starts it), and the
# city search the menu's Home city… runs.
{ kubaosPkgs, ... }:
{
  home.packages = [ kubaosPkgs.kubaos-weather ];
}
