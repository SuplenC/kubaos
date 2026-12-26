pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K

// The "Shell only" page's weather: the WeatherSky page's samples
// (`design/mockups/src/pages/molecules/weather-sky.ts`), with its words.
K.Section {
    id: root

    // A live sky is held this many seconds in: the page is grabbed once it draws no frame, and two
    // grabs of it have to be one picture.
    readonly property real held: 2
    readonly property int day: 14
    readonly property int dusk: 19
    readonly property int night: 22
    readonly property var weathers: [
        {
            weather: "clear",
            name: "Clear",
            feels: "18°"
        },
        {
            weather: "fair",
            name: "Fair",
            feels: "16°"
        },
        {
            weather: "partly",
            name: "Partly cloudy",
            feels: "12°"
        },
        {
            weather: "overcast",
            name: "Overcast",
            feels: "10°"
        },
        {
            weather: "fog",
            name: "Fog",
            feels: "6°"
        },
        {
            weather: "rain",
            name: "Rain",
            feels: "9°"
        },
        {
            weather: "thunderstorm",
            name: "Thunderstorm",
            feels: "14°"
        },
        {
            weather: "snow",
            name: "Snow",
            feels: "−6°"
        },
        {
            weather: "hail",
            name: "Hail",
            feels: "2°"
        }
    ]
    readonly property var cities: [
        {
            city: "Tokyo",
            time: "05:47",
            temperature: "18°",
            offset: "+8 h",
            weather: "fair"
        },
        {
            city: "New York",
            time: "16:47",
            temperature: "9°",
            offset: "−5 h",
            weather: "rain",
            readings: {
                rain: 2.5
            }
        },
        {
            city: "London",
            time: "20:47",
            temperature: "11°",
            offset: "−1 h",
            weather: "overcast"
        },
        {
            city: "Reykjavik",
            time: "20:47",
            temperature: "−2°",
            offset: "−1 h",
            weather: "snow"
        },
        {
            city: "Rio de Janeiro",
            time: "17:47",
            temperature: "27°",
            offset: "−4 h",
            weather: "partly"
        },
        {
            city: "Seattle–Tacoma–Bellevue",
            time: "12:47",
            temperature: "13°",
            offset: "−9 h",
            weather: "fog"
        },
        {
            city: "Sydney",
            time: "07:47",
            temperature: "22°",
            offset: "+10 h",
            weather: "clear"
        },
        {
            city: "Cairo",
            time: "22:47",
            temperature: "31°",
            offset: "+1 h",
            weather: "clear"
        }
    ].map((city, i) => Object.assign({
                hour: Number(city.time.slice(0, 2)) + Number(city.time.slice(3)) / 60,
                seed: i * 5
            }, city))

    title: "WeatherSky"
    description: "A sky for an hour and a weather, and the cards on it: home's, live and held, in its states, offline, old and with no city; the banner; the nine weathers by day, at dusk and by night; a city's card in its states; and one to eight cities."

    component Home: K.HomeWeatherCard {
        readonly property string said: root.weathers.find(each => each.weather === weather)?.name ?? ""

        implicitWidth: K.Tokens.size.panel
        moment: root.held
        pressable: false
        hour: root.day
        weather: "rain"
        place: "Warsaw"
        temperature: "12°"
        condition: said
        high: "14°"
        low: "7°"
    }

    component Head: K.WeatherBanner {
        implicitWidth: K.Tokens.size.column
        moment: root.held
        hour: root.day
        temperature: "12°"
        feels: "10°"
        high: "14°"
        low: "7°"
    }

    component City: K.CityCard {
        // One of `cities`, or an object like one.
        property var told: root.cities[0]

        implicitWidth: Math.floor((K.Tokens.size.column - 3 * K.Tokens.space.s8) / 4 * dpr) / dpr
        city: told.city
        time: told.time
        temperature: told.temperature
        offset: told.offset
        hour: told.hour
        weather: told.weather
        readings: told.readings ?? ({})
        seed: told.seed
    }

    component Weathers: K.Flow {
        id: weathers

        required property int hour

        gap: K.Tokens.space.s24

        Repeater {
            model: root.weathers.length

            City {
                required property int index
                readonly property var one: root.weathers[index]

                pressable: false
                told: ({
                        city: one.name,
                        time: `${weathers.hour}:00`,
                        temperature: one.feels,
                        offset: "",
                        hour: weathers.hour,
                        weather: one.weather,
                        seed: index * 7
                    })
            }
        }
    }

    component Cities: Item {
        property alias cities: row.cities

        implicitWidth: K.Tokens.size.column
        implicitHeight: row.implicitHeight

        K.CityRow {
            id: row

            width: parent.width
        }
    }

    K.Stack {
        gap: K.Tokens.space.s24

        K.Flow {
            gap: K.Tokens.space.s24

            Head {
                weather: "rain"
                readings: ({
                        rain: 7.5
                    })
                condition: "Rain"
                seed: 11
            }

            Home {
                readings: ({
                        rain: 7.5
                    })
                seed: 11
            }

            City {
                pressable: false
                told: ({
                        city: "Tokyo",
                        time: "14:00",
                        temperature: "18°",
                        offset: "+8 h",
                        hour: root.day,
                        weather: "rain",
                        readings: {
                            rain: 7.5
                        },
                        seed: 37
                    })
            }

            Home {
                readings: ({
                        rain: 7.5
                    })
                seed: 3
            }

            Head {
                weather: "snow"
                condition: "Snow"
                seed: 5
            }

            Home {
                weather: "thunderstorm"
                reduced: true
                seed: 3
            }
        }

        Weathers {
            hour: root.day
        }

        Weathers {
            hour: root.dusk
        }

        Weathers {
            hour: root.night
        }

        K.Flow {
            gap: K.Tokens.space.s24

            City {
            }

            City {
                preview: "hovered"
            }

            City {
                preview: "pressed"
            }

            City {
                focused: true
            }
        }

        K.Flow {
            gap: K.Tokens.space.s24

            Home {
                hour: root.night
                weather: "partly"
                seed: 2
            }

            Home {
                hour: root.night
                weather: "partly"
                seed: 2
                age: "2 h ago"
            }

            Home {
                lacks: "connection"
            }

            Home {
                lacks: "city"
            }

            Home {
                weather: "hail"
                seed: 4
            }

            Home {
                weather: "fair"
                seed: 1
            }
        }

        K.Flow {
            gap: K.Tokens.space.s24

            Repeater {
                model: [
                    {},
                    {
                        preview: "hovered"
                    },
                    {
                        preview: "pressed"
                    },
                    {
                        focused: true
                    },
                    {
                        focused: true,
                        signs: 0
                    }
                ]

                Home {
                    required property var modelData

                    pressable: true
                    readings: ({
                            rain: 7.5
                        })
                    seed: 9
                    preview: modelData.preview ?? ""
                    focused: modelData.focused ?? false
                    signs: modelData.signs ?? K.Look.signs
                }
            }
        }

        K.Flow {
            gap: K.Tokens.space.s24

            City {
                told: root.cities[5]
            }

            Repeater {
                model: [[0], [0, 1], [0, 1, 2], [0, 1, 4, 5], [0, 1, 2, 3, 4, 5], [0, 1, 2, 3, 4, 5, 6, 7]]

                Cities {
                    required property var modelData

                    cities: modelData.map(i => root.cities[i])
                }
            }
        }
    }
}
