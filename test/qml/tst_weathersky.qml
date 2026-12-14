import QtQuick
import QtTest
import KubaOS.Components as K
import "../../qml/KubaOS/Components/falling.js" as Falling
import "../../qml/KubaOS/Components/sky.js" as Sky

// A WeatherSky eases to the weather it is given and draws only while it is live; what falls lands
// on the words' ink; and one card's sky is carried into another's place and goes on there.
TestCase {
    id: suite

    name: "WeatherSky"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 800
    // design-allow(size): a test's fixture, not a design value.
    height: 600
    visible: true

    Item {
        id: view

        // design-allow(size): a test's fixture, not a design value.
        width: 800
        // design-allow(size): a test's fixture, not a design value.
        height: 600
        clip: true

        K.HomeWeatherCard {
            id: home

            width: K.Tokens.size.panel
            height: implicitHeight
            hour: 14
            weather: "rain"
            place: "Warsaw"
            temperature: "12°"
            condition: "Rain"
            high: "14°"
            low: "7°"
        }

        K.CityRow {
            id: row

            // design-allow(size): a test's fixture, not a design value.
            y: 200
            width: K.Tokens.size.column
            height: implicitHeight
            cities: [
                {
                    city: "Tokyo",
                    time: "05:47",
                    temperature: "18°",
                    offset: "+8 h",
                    hour: 5.75,
                    weather: "rain"
                },
                {
                    city: "Cairo",
                    time: "22:47",
                    temperature: "31°",
                    offset: "+1 h",
                    hour: 22.75,
                    weather: "clear"
                }
            ]
        }

        K.WeatherBanner {
            id: banner

            // design-allow(size): a test's fixture, not a design value.
            y: 400
            width: K.Tokens.size.column
            height: implicitHeight
            hour: 5.75
            weather: "rain"
            temperature: "18°"
            condition: "Rain"
            feels: "16°"
            high: "21°"
            low: "13°"
        }

        K.WeatherCarry {
            id: over

            anchors.fill: parent
        }
    }

    SignalSpy {
        id: landed

        target: over
        signalName: "landed"
    }

    SignalSpy {
        id: opened

        target: row
        signalName: "opened"
    }

    function init() {
        K.Motion.reduced = false;
        home.moment = -1;
        home.paused = false;
        home.still = false;
        home.weather = "rain";
        home.y = 0;
        landed.clear();
        opened.clear();
        wait(50);
    }

    function cleanup() {
        K.Motion.reduced = false;
    }

    function test_the_weathers_usual_readings_fill_in_for_those_left_out() {
        const readings = Sky.readingsOf("rain", {
            rain: 7.5
        });

        compare(readings.rain, 7.5);
        compare(readings.wind, 7);
        compare(readings.visibility, 8);
        compare(Sky.TYPICAL.rain.sky.cover, 1);
    }

    function test_hail_falls_before_snow_and_snow_before_the_rain_it_outweighs_data() {
        return [
            {
                weather: "clear",
                readings: {},
                falls: ""
            },
            {
                weather: "rain",
                readings: {},
                falls: "rain"
            },
            {
                weather: "snow",
                readings: {},
                falls: "snow"
            },
            {
                weather: "snow",
                readings: {
                    rain: 2
                },
                falls: "rain"
            },
            {
                weather: "thunderstorm",
                readings: {
                    hail: "heavy"
                },
                falls: "hail"
            },
            {
                weather: "rain",
                readings: {
                    rain: 0
                },
                falls: "rain"
            }
        ].map(each => Object.assign({
                tag: `${each.weather} ${JSON.stringify(each.readings)}`
            }, each));
    }

    function test_hail_falls_before_snow_and_snow_before_the_rain_it_outweighs(data) {
        compare(Sky.falling(data.weather, Sky.readingsOf(data.weather, data.readings)), data.falls);
    }

    function test_a_bigger_card_takes_less_density() {
        const readings = Sky.readingsOf("rain", {});

        verify(Sky.fallOf("rain", readings, 2 * Sky.HOME_AREA).density < Sky.fallOf("rain", readings, Sky.HOME_AREA).density);
    }

    // A fall of `kind` over a box, its box 100 down it, played `seconds` on.
    function played(kind, seconds) {
        const fall = Falling.make(kind, Falling.numbers(3));
        Falling.set(fall, {
            density: 1,
            speed: 1,
            wind: 0
        }, 400, 200);
        const [x, y, right, bottom] = [100, 100, 300, 150];
        Falling.land(fall, [
            {
                x,
                y,
                right,
                bottom
            }
        ]);
        for (let at = 0; at < seconds; at += 1 / 60)
            Falling.step(fall, 1 / 60);
        return fall;
    }

    function test_rain_splashes_and_snow_and_hail_settle_on_what_they_land_on() {
        verify(played("rain", 2).splashes.length > 0);
        verify(played("snow", 12).settled.some(piece => piece.active && piece.on));
        verify(played("hail", 3).settled.some(piece => piece.active && piece.on));
    }

    function test_the_same_chances_make_the_same_picture() {
        const places = fall => JSON.stringify(fall.drops.map(drop => [drop.x, drop.y]));

        compare(places(played("snow", 1)), places(played("snow", 1)));
    }

    function test_a_change_of_density_keeps_the_drops_that_stay() {
        const fall = played("rain", 1);
        const first = fall.drops[0];
        const place = first.y;
        const before = fall.drops.length;

        Falling.set(fall, {
            density: 0.5,
            speed: 1,
            wind: 0
        }, 400, 200);

        verify(fall.drops.length < before);
        compare(fall.drops[0], first);
        compare(first.y, place);
    }

    function test_a_live_sky_moves_and_a_paused_one_holds() {
        verify(home.sky.live);
        const before = home.sky.time;
        tryVerify(() => home.sky.time > before);

        home.paused = true;
        verify(!home.sky.live);
        const held = home.sky.time;
        wait(100);
        compare(home.sky.time, held);
    }

    function test_a_sky_scrolled_out_of_its_view_draws_nothing() {
        home.y = -home.height;
        verify(!home.sky.live);

        home.y = -home.height / 2;
        verify(home.sky.live);
    }

    function test_reduced_motion_is_one_picture_with_nothing_falling() {
        K.Motion.reduced = true;

        verify(!home.sky.live);
        tryVerify(() => home.sky.fall === null);
        home.weather = "clear";
        compare(home.sky.now, home.sky.goal);
    }

    function test_a_change_of_weather_is_a_blend() {
        const before = home.sky.now.cover;
        home.weather = "clear";

        fuzzyCompare(home.sky.now.cover, before, 0.2);
        tryVerify(() => home.sky.now.cover < 0.9);
        home.sky.land();
        compare(home.sky.now, home.sky.goal);
    }

    function test_a_held_moment_is_one_picture() {
        home.moment = 1;
        tryVerify(() => Math.abs(home.sky.time - home.seed - 1) < 0.02);
        const places = JSON.stringify(home.sky.fall.drops.map(drop => drop.y));

        home.sky.hold();

        compare(JSON.stringify(home.sky.fall.drops.map(drop => drop.y)), places);
        verify(!home.sky.live);
    }

    function test_what_falls_lands_on_the_ink_of_each_figure_and_word() {
        // "12°" a box to a figure, "Rain" one, and "Warsaw · 14° / 7°" one to a word.
        compare(home.sky.boxes.length, 3 + 1 + 5);
        for (const box of home.sky.boxes) {
            verify(box.x > 0 && box.right < home.width);
            verify(box.y > 0 && box.bottom <= home.height);
        }
    }

    function test_a_press_opens_the_city_pressed() {
        mouseClick(row.cardAt(1));

        compare(opened.count, 1);
        compare(opened.signalArguments[0][0], 1);
    }

    function test_a_citys_sky_is_carried_into_the_banner_and_back() {
        const card = row.cardAt(0);
        const drift = card.sky.drift;

        over.carry(card, banner);
        verify(over.carrying);
        verify(card.emptied);
        compare(card.sky.live, false);
        landed.wait(5000);

        verify(!over.carrying);
        verify(card.emptied);
        verify(!banner.emptied);
        verify(banner.sky.drift > drift);
        for (const piece of [...card.pieces, ...banner.pieces]) {
            compare(piece.opacity, 1);
            compare(piece.scale, 1);
        }

        over.carry(banner, card);
        landed.wait(5000);

        verify(!card.emptied);
        verify(banner.emptied);
        verify(!card.sky.live);
        banner.emptied = false;
    }

    function test_reduced_motion_lands_a_carry_at_once() {
        K.Motion.reduced = true;

        over.carry(row.cardAt(0), banner);

        compare(landed.count, 1);
        verify(!over.carrying);
        verify(row.cardAt(0).emptied);
        row.cardAt(0).emptied = false;
    }
}
