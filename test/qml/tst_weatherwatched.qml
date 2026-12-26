import QtQuick
import QtTest
import "../../config/quickshell/services/watched.js" as Watched

// The warnings are read for the one city the clock card shows the weather of, and for none while
// it shows none.
TestCase {
    name: "WeatherWatched"

    function known(whose: string): bool {
        return whose === "home" || whose === "Asia/Tokyo";
    }

    function test_nothing_is_watched_while_the_clock_is_closed() {
        compare(Watched.watched("", "weather", "home", known), "");
        compare(Watched.watched("audio", "weather", "home", known), "");
    }

    function test_nothing_is_watched_while_the_clock_shows_the_clock() {
        compare(Watched.watched("clock", "clock", "home", known), "");
    }

    function test_home_or_a_clocks_zone_is_watched_while_its_weather_shows() {
        compare(Watched.watched("clock", "weather", "home", known), "home");
        compare(Watched.watched("clock", "weather", "Asia/Tokyo", known), "Asia/Tokyo");
    }

    function test_a_zone_with_no_city_known_is_not_watched() {
        compare(Watched.watched("clock", "weather", "Africa/Cairo", known), "");
        compare(Watched.watched("clock", "weather", "home", () => false), "");
    }
}
