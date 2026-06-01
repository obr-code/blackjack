use crate::blackjack::Action;

pub const HARD: [[Action; 10]; 10] = [
	[Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  ],
	[Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  ],
	[Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  ],
	[Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  ],
	[Action::Hit  , Action::Hit  , Action::Stand, Action::Stand, Action::Stand, Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  ],
	[Action::Hit  , Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  ],
	[Action::Hit  , Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  ],
	[Action::Hit  , Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  ],
	[Action::Hit  , Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  ],
	[Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Stand],
];
pub const SOFT: [[Action; 10]; 8] = [
	[Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  ],
	[Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  ],
	[Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  ],
	[Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  ],
	[Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  ],
	[Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Hit  , Action::Stand, Action::Stand, Action::Hit  , Action::Hit  ],
	[Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Hit  , Action::Stand, Action::Stand, Action::Stand, Action::Stand],
	[Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Stand, Action::Stand],
];