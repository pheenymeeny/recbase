pub enum Visibility {
    Private,
    Public
}

pub enum Privilege {
    Read,
    ReadWrite,
    Admin
}

pub enum TicketStatus {
    Open,
    Closed
}

pub enum ProposalStatus {
    Open,
    Closed,
    Merged
}

pub enum ProposalReviewState {
    Pending,
    Approved,
    ChangesRequested
}