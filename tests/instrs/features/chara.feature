Feature: Character creation logic
    Background:
        Given a character named "test"

    Scenario: Basic character creation
        Then the character is named "test"
        And it has 0 items in inventory

    Scenario Outline: Adding items to inventory
        Given an <category> item named "<name>"
        When <nb> of this item are given to the character
        Then the character has <nb> of "<name>"

        Examples:
            |category|name |nb|
            |artifact|spoon|1 |
            |misc    |fork |2 |
            |weapon  |knife|3 |
            |armor   |apron|4 |

    Scenario Outline: Characters belong to a TTRPG system
        Given the campaign is using the <system> system
        And the character is in that campaign
        Then it lists all the stats for the <system> system
        And it lists all the specialisations for the <system> system

        Examples:
            |system|
            |Tanzai|
