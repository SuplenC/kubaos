// A quiet item, one that folds into the ⋯ first as the bar narrows: there it is the menu's entry
// `label`, with its `symbol`, and taking that does what a click on the item does. `called` is what
// the ⋯'s hint calls it.
BarItem {
    required property string symbol
    required property string label
    required property string called
}
